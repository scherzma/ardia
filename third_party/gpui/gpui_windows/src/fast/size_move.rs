//! Keeps everything on the thread moving while Windows runs its own loop to move or resize a
//! window.
//!
//! That loop dispatches posted messages before mouse input, and mouse input before `WM_PAINT` and
//! `WM_TIMER`. While the pointer moves, a window that waits for its paint message is not redrawn,
//! so the loop's window draws from `WM_SIZE` itself ([`draws_on_size`]).
//!
//! An application attached to another program's message loop shares the thread with that program,
//! whose loop is not running either. [`HostTurns`] posts a message every few milliseconds that
//! gives the host a turn.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{PostMessageW, WM_NULL},
};

use crate::{SafeHwnd, WM_GPUI_HOST_TURN};

const TURN_INTERVAL: Duration = Duration::from_millis(4);
/// A host may do one small piece of work each time it is asked, so a turn asks more than once.
const TURN_ROUNDS: usize = 8;
const TURN_LENGTH: Duration = Duration::from_millis(2);

pub(crate) type HostTurn = Rc<dyn Fn()>;

thread_local! {
    static HOST_TURN: RefCell<Option<HostTurn>> = const { RefCell::new(None) };
    static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
    static IN_TURN: Cell<bool> = const { Cell::new(false) };
}

struct Running {
    window: HWND,
    turns: Option<HostTurns>,
}

struct HostTurns {
    stopped: Arc<AtomicBool>,
    posted: Arc<AtomicBool>,
}

impl Drop for HostTurns {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
    }
}

impl HostTurns {
    fn start(platform_window: HWND, validation_number: usize) -> Option<Self> {
        let turns = Self {
            stopped: Arc::default(),
            posted: Arc::default(),
        };
        let (stopped, posted) = (turns.stopped.clone(), turns.posted.clone());
        let platform_window = SafeHwnd::from(platform_window);
        std::thread::Builder::new()
            .name("HostTurns".to_owned())
            .spawn(move || {
                while !stopped.load(Ordering::Acquire) {
                    // A turn that is still waiting keeps the queue from filling with more.
                    if !posted.swap(true, Ordering::AcqRel)
                        && unsafe {
                            PostMessageW(
                                Some(platform_window.as_raw()),
                                WM_GPUI_HOST_TURN,
                                WPARAM(validation_number),
                                LPARAM(0),
                            )
                        }
                        .is_err()
                    {
                        break;
                    }
                    std::thread::sleep(TURN_INTERVAL);
                }
            })
            .log_err()?;
        Some(turns)
    }
}

/// Sets what gives the host a turn, for the platform attached on this thread.
pub(crate) fn set_host_turn(turn: Option<HostTurn>) {
    HOST_TURN.set(turn);
}

/// Windows began moving or resizing `window`.
pub(crate) fn entered(window: HWND, platform_window: HWND, validation_number: usize) {
    let attached = HOST_TURN.with_borrow(Option::is_some);
    let turns = attached
        .then(|| HostTurns::start(platform_window, validation_number))
        .flatten();
    RUNNING.set(Some(Running { window, turns }));
}

/// Windows is done moving or resizing `window`, or the window is gone.
pub(crate) fn exited(window: HWND) {
    RUNNING.with_borrow_mut(|running| {
        if running.as_ref().is_some_and(|loop_| loop_.window == window) {
            running.take();
        }
    });
}

/// Whether `window` is the one being moved or resized, so its new size is drawn at once.
pub(crate) fn draws_on_size(window: HWND) -> bool {
    RUNNING.with_borrow(|running| running.as_ref().is_some_and(|loop_| loop_.window == window))
}

/// Gives the host a turn, unless the app is in the middle of an update or a turn is running.
pub(crate) fn host_turn(platform_window: HWND) {
    let running = RUNNING.with_borrow(|running| {
        let posted = running.as_ref()?.turns.as_ref()?.posted.clone();
        Some(posted)
    });
    let Some(posted) = running else {
        return;
    };
    posted.store(false, Ordering::Release);
    if gpui::app_is_borrowed() || IN_TURN.replace(true) {
        return;
    }
    let _turn = gpui_util::defer(|| IN_TURN.set(false));
    let Some(turn) = HOST_TURN.with_borrow(Clone::clone) else {
        return;
    };
    let began = Instant::now();
    for _ in 0..TURN_ROUNDS {
        // A host may take one message off the queue each time. Posted messages come first, so with
        // one waiting it never takes the mouse input that Windows' loop is waiting for.
        let posted = unsafe { PostMessageW(Some(platform_window), WM_NULL, WPARAM(0), LPARAM(0)) };
        if posted.log_err().is_none() {
            return;
        }
        turn();
        if began.elapsed() >= TURN_LENGTH || RUNNING.with_borrow(Option::is_none) {
            return;
        }
    }
}
