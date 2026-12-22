use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, FindWindowExW, GetWindowThreadProcessId, HWND_MESSAGE,
    IsWindow, PostMessageW, SendMessageW, WM_CLOSE, WM_USER, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_POPUP,
};

use crate::desktop::{ApiTransport, ArdiaEngineApi, DesktopEngine};
use crate::error::{EngineError, EngineResult};
use crate::types::{EngineBackend, Rect};

pub type WindowsEngine = DesktopEngine<ApiTransport>;

#[allow(clippy::missing_safety_doc)]
pub unsafe fn from_api(api: *const ArdiaEngineApi) -> EngineResult<WindowsEngine> {
    DesktopEngine::new(unsafe { ApiTransport::new(api, EngineBackend::Windows) }?)
}

const PUMP_WINDOW_CLASS: &str = "Chrome_MessageWindow";
const PUMP_HAS_WORK: u32 = WM_USER + 1;

thread_local! {
    static PUMPS: RefCell<Vec<*mut c_void>> = const { RefCell::new(Vec::new()) };
}

pub fn run_waiting_work() {
    let mut pumps = PUMPS.take();
    if pumps.is_empty() || !pumps.iter().all(|pump| is_on_this_thread(*pump)) {
        pumps = pump_windows();
    }
    PUMPS.set(pumps.clone());
    for pump in pumps {
        unsafe { SendMessageW(pump, PUMP_HAS_WORK, 0, 0) };
    }
}

fn is_on_this_thread(window: *mut c_void) -> bool {
    unsafe { GetWindowThreadProcessId(window, null_mut()) == GetCurrentThreadId() }
}

fn pump_windows() -> Vec<*mut c_void> {
    let class = wide(PUMP_WINDOW_CLASS);
    let mut found = null_mut();
    let mut pumps = Vec::new();
    loop {
        found = unsafe { FindWindowExW(HWND_MESSAGE, found, class.as_ptr(), null()) };
        if found.is_null() {
            return pumps;
        }
        if is_on_this_thread(found) {
            pumps.push(found);
        }
    }
}

const OFF_SCREEN: i32 = -32000;
const LARGEST_SIDE: f64 = 16384.0;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn side(value: f64) -> i32 {
    value.round().clamp(1.0, LARGEST_SIDE) as i32
}

pub(crate) fn create_hidden_window(frame: Rect) -> EngineResult<u64> {
    let class = wide("STATIC");
    let title = wide("Ardia hidden pages");
    let window = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            OFF_SCREEN,
            OFF_SCREEN,
            side(frame.width),
            side(frame.height),
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        )
    };
    if window.is_null() {
        return Err(EngineError::failed(format!(
            "Windows didn't make a hidden page window: {}",
            std::io::Error::last_os_error()
        )));
    }
    Ok(window as usize as u64)
}

pub(crate) fn destroy_hidden_window(window_handle: u64) -> EngineResult<()> {
    let window = window_handle as usize as *mut c_void;
    if window.is_null() || unsafe { IsWindow(window) } == 0 {
        return Ok(());
    }
    if unsafe { DestroyWindow(window) } != 0 {
        return Ok(());
    }
    Err(EngineError::failed(format!(
        "Windows didn't destroy a hidden page window: {}",
        std::io::Error::last_os_error()
    )))
}

pub(crate) fn close_hidden_window_later(window_handle: u64) -> EngineResult<()> {
    let window = window_handle as usize as *mut c_void;
    if window.is_null() || unsafe { IsWindow(window) } == 0 {
        return Ok(());
    }
    if unsafe { PostMessageW(window, WM_CLOSE, 0, 0) } != 0 {
        return Ok(());
    }
    let posting = std::io::Error::last_os_error();
    unsafe { SendMessageW(window, WM_CLOSE, 0, 0) };
    if unsafe { IsWindow(window) } == 0 {
        return Ok(());
    }
    Err(EngineError::failed(format!(
        "Windows didn't take a close for a hidden page window: posting failed ({posting}) and sending one left it open"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::Cell;
    use std::sync::Once;
    use std::sync::mpsc::channel;

    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DispatchMessageW, GetForegroundWindow, GetWindowRect, IsWindowVisible, MSG,
        PM_REMOVE, PeekMessageW, RegisterClassW, WNDCLASSW,
    };

    thread_local! {
        static TURNS: Cell<usize> = const { Cell::new(0) };
    }

    unsafe extern "system" fn count_turns(
        window: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if message == PUMP_HAS_WORK {
            TURNS.set(TURNS.get() + 1);
            return 0;
        }
        unsafe { DefWindowProcW(window, message, wparam, lparam) }
    }

    fn pump_window() -> *mut c_void {
        static CLASS: Once = Once::new();
        let class = wide(PUMP_WINDOW_CLASS);
        CLASS.call_once(|| {
            let made = WNDCLASSW {
                lpfnWndProc: Some(count_turns),
                lpszClassName: class.as_ptr(),
                ..Default::default()
            };
            assert_ne!(unsafe { RegisterClassW(&raw const made) }, 0);
        });
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null(),
            )
        };
        assert!(!window.is_null());
        window
    }

    #[test]
    fn waiting_work_runs_on_this_threads_pump_and_on_no_other() {
        run_waiting_work();
        assert_eq!(TURNS.get(), 0, "nothing to run without a pump");
        let mine = pump_window();
        let (made, ready) = channel();
        let (asked, done) = channel::<()>();
        let other = std::thread::spawn(move || {
            let theirs = pump_window();
            made.send(()).unwrap();
            done.recv().unwrap();
            let mut message = MSG::default();
            while unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) } != 0 {
                unsafe { DispatchMessageW(&message) };
            }
            unsafe { DestroyWindow(theirs) };
            TURNS.get()
        });
        ready.recv().unwrap();
        run_waiting_work();
        run_waiting_work();
        assert_eq!(TURNS.get(), 2);
        asked.send(()).unwrap();
        assert_eq!(
            other.join().unwrap(),
            0,
            "another thread's pump is left alone"
        );
        unsafe { DestroyWindow(mine) };
        run_waiting_work();
        assert_eq!(TURNS.get(), 2);
    }

    struct Made(Option<u64>);

    impl Made {
        fn window(&self) -> *mut c_void {
            self.0.expect("still made") as usize as *mut c_void
        }

        fn destroy(&mut self) -> EngineResult<()> {
            let Some(handle) = self.0 else {
                return Ok(());
            };
            destroy_hidden_window(handle)?;
            self.0 = None;
            Ok(())
        }
    }

    impl Drop for Made {
        fn drop(&mut self) {
            let _ = self.destroy();
        }
    }

    #[test]
    fn a_hidden_page_window_stays_invisible_off_screen_and_unfocused_until_destroyed() {
        let mut made = Made(Some(
            create_hidden_window(Rect::new(0.0, 0.0, 400.0, 300.0)).unwrap(),
        ));
        let window = made.window();
        assert_ne!(unsafe { IsWindow(window) }, 0);
        assert_eq!(unsafe { IsWindowVisible(window) }, 0);
        assert_ne!(unsafe { GetForegroundWindow() }, window);
        let mut bounds = RECT::default();
        assert_ne!(unsafe { GetWindowRect(window, &mut bounds) }, 0);
        assert_eq!((bounds.left, bounds.top), (OFF_SCREEN, OFF_SCREEN));
        assert_eq!(
            (bounds.right - bounds.left, bounds.bottom - bounds.top),
            (400, 300)
        );
        assert_eq!(made.destroy(), Ok(()));
        assert_eq!(unsafe { IsWindow(window) }, 0);
    }

    #[test]
    fn a_hidden_page_window_asked_to_close_later_is_gone_once_its_close_runs() {
        let mut made = Made(Some(
            create_hidden_window(Rect::new(0.0, 0.0, 400.0, 300.0)).unwrap(),
        ));
        let window = made.window();
        assert_eq!(close_hidden_window_later(made.0.unwrap()), Ok(()));
        let mut message = unsafe { std::mem::zeroed::<MSG>() };
        while unsafe { PeekMessageW(&mut message, window, 0, 0, PM_REMOVE) } != 0 {
            unsafe { DispatchMessageW(&message) };
        }
        assert_eq!(unsafe { IsWindow(window) }, 0);
        made.0 = None;
        assert_eq!(close_hidden_window_later(window as usize as u64), Ok(()));
    }

    #[test]
    fn a_hidden_page_window_side_is_clamped_to_what_windows_takes() {
        assert_eq!(side(0.0), 1);
        assert_eq!(side(-5.0), 1);
        assert_eq!(side(400.4), 400);
        assert_eq!(side(1.0e9), LARGEST_SIDE as i32);
    }
}
