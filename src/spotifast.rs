//! Spotifast desktop command.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod entrypoint;

fn main() -> eframe::Result<()> {
    #[cfg(target_os = "macos")]
    if std::env::args_os().nth(1).as_deref() == Some(SOLOIST_EXEC.as_ref()) {
        std::process::exit(soloist_exec());
    }
    entrypoint::run()
}

/// `spotifast --soloist-exec <program> <args>`: Spotifast starts Soloist
/// through this, so the child keeps its pid and parent but becomes its own
/// responsible process. Per-app audio tools (SoundSource) then tell
/// Soloist's dry output apart from Spotifast's processed replay.
#[cfg(target_os = "macos")]
const SOLOIST_EXEC: &str = "--soloist-exec";

/// Replaces this process with argv[2..], disclaiming responsibility.
/// Returns only on failure.
#[cfg(target_os = "macos")]
fn soloist_exec() -> i32 {
    use std::{ffi::CString, os::unix::ffi::OsStringExt};
    unsafe extern "C" {
        // Private but stable libSystem call, as used by Chromium and LLDB.
        fn responsibility_spawnattrs_setdisclaim(attr: *mut libc::posix_spawnattr_t, disclaim: i32) -> i32;
    }
    let args: Vec<CString> = std::env::args_os()
        .skip(2)
        .filter_map(|arg| CString::new(arg.into_vec()).ok())
        .collect();
    let Some(program) = args.first() else { return 64 };
    let mut argv: Vec<*mut libc::c_char> = args.iter().map(|arg| arg.as_ptr().cast_mut()).collect();
    argv.push(std::ptr::null_mut());
    // SAFETY: argv and the environment stay alive across the call, which
    // only returns when the exec failed.
    unsafe {
        let mut attr = std::mem::zeroed();
        libc::posix_spawnattr_init(&mut attr);
        libc::posix_spawnattr_setflags(&mut attr, libc::POSIX_SPAWN_SETEXEC as _);
        responsibility_spawnattrs_setdisclaim(&mut attr, 1);
        libc::posix_spawn(std::ptr::null_mut(), program.as_ptr(), std::ptr::null(), &attr,
            argv.as_ptr(), *libc::_NSGetEnviron())
    }
}
