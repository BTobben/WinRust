use std::{ffi::OsString, io, os::windows::ffi::OsStringExt, path::PathBuf, process::Command};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

fn mode(args: &[String]) -> Option<&'static str> {
    match args {
        [flag] if flag == "--compact-os" => Some("/CompactOS:query"),
        [flag, action] if flag == "--compact-os" => match action.as_str() {
            "status" => Some("/CompactOS:query"),
            "enable" => Some("/CompactOS:always"),
            "disable" => Some("/CompactOS:never"),
            _ => None,
        },
        _ => None,
    }
}

fn system_compact() -> io::Result<PathBuf> {
    let mut buffer = vec![0u16; 260];
    loop {
        // Windows returns the required capacity, including the terminator, if the buffer is too small.
        let len = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        if len == 0 { return Err(io::Error::last_os_error()); }
        if len < buffer.len() {
            return Ok(PathBuf::from(OsString::from_wide(&buffer[..len])).join("compact.exe"));
        }
        buffer.resize(len, 0);
    }
}

pub fn run(args: &[String]) -> i32 {
    let Some(option) = mode(args) else {
        eprintln!("Usage: rs-du --compact-os [status|enable|disable]");
        return 2;
    };
    match system_compact().and_then(|exe| Command::new(exe).arg(option).status()) {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => { eprintln!("compact.exe: {error}"); 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(line: &str) -> Option<&'static str> {
        mode(&line.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
    }
    #[test]
    fn status_by_default_and_changes_only_by_explicit_request() {
        assert_eq!(parse("--compact-os"), Some("/CompactOS:query"));
        assert_eq!(parse("--compact-os status"), Some("/CompactOS:query"));
        assert_eq!(parse("--compact-os enable"), Some("/CompactOS:always"));
        assert_eq!(parse("--compact-os disable"), Some("/CompactOS:never"));
        for invalid in ["D: --compact-os enable", "--compact-os --apply", "--clean --compact-os"] {
            assert_eq!(parse(invalid), None);
        }
    }
}
