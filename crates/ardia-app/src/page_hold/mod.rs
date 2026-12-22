#[cfg_attr(not(windows), path = "stub.rs")]
#[cfg_attr(windows, path = "windows.rs")]
mod platform;

pub(crate) use platform::PageHold;
