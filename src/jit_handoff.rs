//! The `nekomata` -> `nekomata-jit` hand-off for `run` and `dev` (ADR 0012).
//!
//! A source project that declares `lua_vm = "luajit"` is handed to the
//! `nekomata-jit` installed next to this executable, with the same
//! arguments, on platforms that have LuaJIT. `nekomata-jit` runs the whole
//! session, live reload included. Elsewhere the game runs here on `lua55`.
//! The decision itself is [`crate::lua_vm::handoff`]; this module is the
//! process side. On Unix the hand-off replaces this process (`exec`); on
//! Windows, which has no `exec`, it runs `nekomata-jit` as a child and
//! exits with its exit code.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::config::declared_lua_vm;
use crate::error::{Error, Result};
use crate::lua_vm::{Handoff, LuaVm, handoff};
use crate::templates::Target;
use crate::vfs::{FsBacked, VirtualFs};

/// Hands the game at `script_path` to `nekomata-jit` if it declares
/// `luajit` and this platform has LuaJIT; otherwise returns so the caller
/// runs it here. The declared VM is [`declared_lua_vm`]'s decision, so a
/// `luajit` game whose `main.lua` doesn't compile on Lua 5.5 still hands
/// off. `nekomata-jit` never hands off, so it doesn't read it here.
pub fn maybe_hand_off(script_path: &Path) -> Result<()> {
    if LuaVm::RUNNING == LuaVm::Luajit {
        return Ok(());
    }
    let vfs: Rc<dyn VirtualFs> = Rc::new(FsBacked::from_script_path(script_path));
    let declared = declared_lua_vm(&vfs);
    let has_luajit = Target::host().is_some_and(Target::has_luajit);
    match handoff(declared, LuaVm::RUNNING, has_luajit) {
        Handoff::Stay => Ok(()),
        Handoff::StayOnLua55 => {
            crate::msg::info!(
                "lua_vm = \"luajit\": no LuaJIT on {}-{}, running on lua55",
                std::env::consts::OS,
                std::env::consts::ARCH
            );
            Ok(())
        }
        Handoff::ToNekomataJit => {
            let exe = std::env::current_exe()
                .map_err(|e| Error::Cli(format!("locating the nekomata executable: {e}")))?;
            let jit = find_nekomata_jit(&exe)?;
            Err(replace_process(&jit))
        }
    }
}

/// Where the `nekomata-jit` next to `exe` lives, whether or not it exists.
pub(crate) fn nekomata_jit_path(exe: &Path) -> PathBuf {
    let dir = exe.parent().unwrap_or(Path::new("."));
    dir.join(format!("nekomata-jit{}", std::env::consts::EXE_SUFFIX))
}

/// The `nekomata-jit` next to `exe`, or an error naming where it looked.
pub(crate) fn find_nekomata_jit(exe: &Path) -> Result<PathBuf> {
    let jit = nekomata_jit_path(exe);
    if jit.is_file() {
        Ok(jit)
    } else {
        Err(Error::Cli(format!(
            "this game declares lua_vm = \"luajit\", but {} is missing. Install \
             nekomata-jit next to nekomata (run the installer again or \
             `nekomata update`; from source: `just install`, or `just build-jit` \
             for target/debug), or set lua_vm = \"lua55\"",
            jit.display()
        )))
    }
}

/// Runs `jit` with this process's arguments in place of this process.
/// Returns only on failure.
#[cfg(unix)]
fn replace_process(jit: &Path) -> Error {
    use std::os::unix::process::CommandExt;
    let err = std::process::Command::new(jit)
        .args(std::env::args_os().skip(1))
        .exec();
    Error::Cli(format!("starting {}: {err}", jit.display()))
}

/// Windows has no `exec`: run `jit` as a child with this process's
/// arguments and exit with its exit code. Returns only on failure.
#[cfg(not(unix))]
fn replace_process(jit: &Path) -> Error {
    match std::process::Command::new(jit)
        .args(std::env::args_os().skip(1))
        .status()
    {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(err) => Error::Cli(format!("starting {}: {err}", jit.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nekomata_jit_next_to_the_running_executable() {
        let dir = tempfile::TempDir::new().unwrap();
        let exe = dir
            .path()
            .join(format!("nekomata{}", std::env::consts::EXE_SUFFIX));
        let jit = dir
            .path()
            .join(format!("nekomata-jit{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&jit, b"").unwrap();
        assert_eq!(find_nekomata_jit(&exe).unwrap(), jit);
    }

    #[test]
    fn a_missing_nekomata_jit_is_a_clear_error_naming_where_it_looked() {
        let dir = tempfile::TempDir::new().unwrap();
        let exe = dir.path().join("nekomata");
        let msg = find_nekomata_jit(&exe).unwrap_err().to_string();
        assert!(msg.contains("lua_vm = \"luajit\""), "{msg}");
        assert!(msg.contains("nekomata-jit"), "{msg}");
        assert!(msg.contains(&dir.path().display().to_string()), "{msg}");
    }
}
