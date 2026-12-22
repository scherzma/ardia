use ardia_engine::Rect;
use ardia_platform::HostWindowHandle;
use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_STYLE, GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowRect,
    IsWindow, IsWindowVisible, SW_HIDE, SetWindowLongPtrW, ShowWindow, WS_VISIBLE,
};

const PAGE_WINDOW_CLASS_PREFIX: &str = "Chrome_WidgetWin_";
const PLACEMENT_SLACK: f64 = 2.0;

pub(crate) struct PageHold {
    page: Option<HWND>,
}

impl PageHold {
    pub(crate) fn begin(owner: HostWindowHandle, frame: Rect) -> Self {
        let page = page_at(owner.as_ptr(), frame);
        if let Some(page) = page {
            mark_visible(page, false);
        }
        Self { page }
    }
}

impl Drop for PageHold {
    fn drop(&mut self) {
        let Some(page) = self.page else {
            return;
        };
        if unsafe { IsWindow(page) != 0 && IsWindowVisible(page) == 0 } {
            mark_visible(page, true);
            unsafe {
                ShowWindow(page, SW_HIDE);
            }
        }
    }
}

fn mark_visible(page: HWND, visible: bool) {
    unsafe {
        let style = GetWindowLongPtrW(page, GWL_STYLE);
        let bit = WS_VISIBLE as isize;
        let style = if visible { style | bit } else { style & !bit };
        SetWindowLongPtrW(page, GWL_STYLE, style);
    }
}

fn page_at(owner: HWND, frame: Rect) -> Option<HWND> {
    let mut origin = POINT { x: 0, y: 0 };
    if unsafe { ClientToScreen(owner, &raw mut origin) } == 0 {
        return None;
    }
    let left = f64::from(origin.x) + frame.x;
    let top = f64::from(origin.y) + frame.y;
    let wanted = [left, top, left + frame.width, top + frame.height];
    let mut pages = visible_pages_of(owner)
        .into_iter()
        .filter(|page| is_at(*page, wanted));
    pages.next().filter(|_| pages.next().is_none())
}

fn is_at(page: HWND, wanted: [f64; 4]) -> bool {
    let mut found = RECT::default();
    if unsafe { GetWindowRect(page, &raw mut found) } == 0 {
        return false;
    }
    [found.left, found.top, found.right, found.bottom]
        .into_iter()
        .zip(wanted)
        .all(|(found, wanted)| (f64::from(found) - wanted).abs() <= PLACEMENT_SLACK)
}

fn visible_pages_of(owner: HWND) -> Vec<HWND> {
    unsafe extern "system" fn collect(window: HWND, found: LPARAM) -> i32 {
        let found = unsafe { &mut *(found as *mut (HWND, Vec<HWND>)) };
        if unsafe { GetWindow(window, GW_OWNER) == found.0 && IsWindowVisible(window) != 0 }
            && is_page_window(window)
        {
            found.1.push(window);
        }
        1
    }
    let mut found = (owner, Vec::new());
    unsafe {
        EnumWindows(Some(collect), &raw mut found as LPARAM);
    }
    found.1
}

fn is_page_window(window: HWND) -> bool {
    let mut class = [0u16; 64];
    let length = unsafe { GetClassNameW(window, class.as_mut_ptr(), class.len() as i32) };
    usize::try_from(length)
        .ok()
        .and_then(|length| class.get(..length))
        .is_some_and(|class| String::from_utf16_lossy(class).starts_with(PAGE_WINDOW_CLASS_PREFIX))
}

#[cfg(test)]
mod tests {
    use std::sync::Once;

    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SW_SHOWNOACTIVATE,
        WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    use super::*;

    const OFF_SCREEN: i32 = -20_000;

    fn window(owner: HWND, [x, y, width, height]: [i32; 4]) -> HWND {
        static CLASS: Once = Once::new();
        let class = windows_sys::w!("Chrome_WidgetWin_HoldTest");
        let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
        CLASS.call_once(|| {
            let made = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            };
            assert_ne!(unsafe { RegisterClassW(&raw const made) }, 0);
        });
        let window = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                std::ptr::null(),
                WS_POPUP,
                OFF_SCREEN + x,
                y,
                width,
                height,
                owner,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            )
        };
        assert!(!window.is_null());
        unsafe {
            ShowWindow(window, SW_SHOWNOACTIVATE);
        }
        window
    }

    fn visible(window: HWND) -> bool {
        unsafe { IsWindowVisible(window) != 0 }
    }

    #[test]
    fn a_page_window_stays_up_only_when_the_next_page_takes_it_over() {
        let owner = window(std::ptr::null_mut(), [0, 0, 600, 400]);
        let page = window(owner, [100, 50, 500, 350]);
        let menu = window(owner, [120, 60, 200, 100]);
        let handle = HostWindowHandle::new(owner as usize).expect("a window handle");
        let slot = Rect::new(100.0, 50.0, 500.0, 350.0);

        let taken_over = PageHold::begin(handle, slot);
        assert!(!visible(page), "the engine sees nothing to hide");
        assert!(visible(menu), "only the page is held");
        unsafe {
            ShowWindow(page, SW_SHOWNOACTIVATE);
        }
        drop(taken_over);
        assert!(visible(page), "the next page is in the same window");

        drop(PageHold::begin(handle, slot));
        assert!(!visible(page), "no page took the window, so it goes away");

        let elsewhere = Rect::new(0.0, 0.0, 40.0, 40.0);
        assert!(PageHold::begin(handle, elsewhere).page.is_none());
        unsafe {
            DestroyWindow(owner);
        }
    }
}
