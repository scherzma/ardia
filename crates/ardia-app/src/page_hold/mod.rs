#[cfg(not(target_os = "windows"))]
#[path = "stub.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "windows.rs"]
mod platform;

pub(crate) use platform::PageHold;
