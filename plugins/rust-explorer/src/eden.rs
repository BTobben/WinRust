//! File window dispatch. Desktop ownership and virtual shell namespaces stay with WinRust.
use std::{ffi::OsString, path::{Path, PathBuf}, process::Command};

#[derive(Debug, PartialEq)]
enum Target {
    Computer,
    Folder(PathBuf),
    Select(PathBuf),
}

fn target(args: &[OsString]) -> Option<Target> {
    let path = match args {
        [] => return Some(Target::Computer),
        [flag, path] if flag == "--select" || flag.to_str().is_some_and(|s| s.eq_ignore_ascii_case("/select,")) => {
            if path.is_empty() { return None; }
            return Some(Target::Select(PathBuf::from(path)));
        }
        [arg] => {
            if let Some(s) = arg.to_str() {
                if s.eq_ignore_ascii_case("shell:MyComputerFolder") { return Some(Target::Computer); }
                if s.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("/select,")) {
                    let item = s[8..].trim_matches('"');
                    return (!item.is_empty()).then(|| Target::Select(item.into()));
                }
                if s.starts_with("--") || s.starts_with("::") || s.get(..6).is_some_and(|p| p.eq_ignore_ascii_case("shell:")) { return None; }
            }
            PathBuf::from(arg)
        }
        _ => return None,
    };
    if path.is_dir() { Some(Target::Folder(path)) }
    else if path.is_file() { Some(Target::Select(path)) }
    else { None }
}

fn launch(request: Target) -> bool {
    let Ok(mut exe) = std::env::current_exe() else { return false };
    exe.set_file_name("EdenExplorer.exe");
    if !exe.is_file() { return false; }
    let mut command = Command::new(exe);
    match request {
        Target::Computer => { command.arg("shell:MyComputerFolder"); }
        Target::Folder(path) => { command.arg("--").arg(path); }
        Target::Select(path) => { command.arg("--select").arg(path); }
    }
    command.spawn().is_ok()
}

pub fn dispatch() -> bool {
    target(&std::env::args_os().skip(1).collect::<Vec<_>>()).is_some_and(launch)
}

pub fn reveal(path: &Path) -> bool { launch(Target::Select(path.to_path_buf())) }

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(args: &[&str]) -> Option<Target> {
        target(&args.iter().map(OsString::from).collect::<Vec<_>>())
    }
    #[test]
    fn keeps_shell_roles_and_handles_file_requests() {
        assert_eq!(parse(&[]), Some(Target::Computer));
        for flag in ["--desktop", "--bin", "shell:ControlPanelFolder", "::{abc}"] {
            assert_eq!(parse(&[flag]), None);
        }
        let item = r"C:\Test folder\hello,world.txt";
        assert_eq!(parse(&["--select", item]), Some(Target::Select(item.into())));
        assert_eq!(parse(&[&format!("/select,{item}")]), Some(Target::Select(item.into())));
        assert_eq!(parse(&["/select,"]), None);
        assert_eq!(target(&[std::env::temp_dir().into_os_string()]), Some(Target::Folder(std::env::temp_dir())));
    }
}
