use std::path::Path;
use std::process::Child;

#[cfg(windows)]
pub fn spawn_installer(path: &Path, args: &[&str], in_background: bool) -> std::io::Result<Child> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows_sys::Win32::System::Threading::{
        BELOW_NORMAL_PRIORITY_CLASS, CREATE_BREAKAWAY_FROM_JOB,
    };
    let priority = if in_background {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        0
    };
    let start = |flags: u32| {
        Command::new(path)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(flags | priority)
            .spawn()
    };
    start(CREATE_BREAKAWAY_FROM_JOB).or_else(|_| start(0))
}

#[cfg(not(windows))]
pub fn spawn_installer(
    _path: &Path,
    _args: &[&str],
    _in_background: bool,
) -> std::io::Result<Child> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "the Windows installer runs only on Windows",
    ))
}
