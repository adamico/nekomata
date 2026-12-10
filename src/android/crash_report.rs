//! The crash report file on Android: `error.txt` in the app's data
//! folder says why the last launch failed, so a player without adb can
//! still send it.

use std::ffi::{CString, c_char, c_int, c_void};
use std::os::fd::{FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// The report players and developers look for.
pub const REPORT_FILE: &str = "error.txt";

/// Where a boot's report is written until something goes wrong.
const PENDING_FILE: &str = "error.txt.pending";

unsafe extern "C" {
    // libc; all async-signal-safe.
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    fn rename(old: *const c_char, new: *const c_char) -> c_int;
}

/// A boot's report file, opened up front so a signal handler can fill it.
pub struct ReportFile {
    fd: RawFd,
    pending: CString,
    report: CString,
}

impl ReportFile {
    /// Starts a boot: removes the last launch's report and opens the
    /// file this boot's report goes to.
    pub fn arm(dir: &Path) -> std::io::Result<Self> {
        let report = dir.join(REPORT_FILE);
        let pending = dir.join(PENDING_FILE);
        remove_if_present(&report)?;
        remove_if_present(&pending)?;
        // Append, so a signal that follows a recorded panic (the abort
        // after it) adds its line instead of overwriting the panic text.
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&pending)?;
        let c_path = |p: &Path| {
            CString::new(p.as_os_str().as_bytes())
                .map_err(|_| std::io::Error::other("NUL in data path"))
        };
        Ok(Self {
            pending: c_path(&pending)?,
            report: c_path(&report)?,
            fd: file.into_raw_fd(),
        })
    }

    /// Appends `text` to the report and publishes it as `error.txt`.
    /// Async-signal-safe: only `write` and `rename`, no allocation.
    pub fn record(&self, text: &[u8]) {
        let mut rest = text;
        while !rest.is_empty() {
            // SAFETY: `fd` is this report's open file and `rest` is a
            // live slice of `rest.len()` bytes.
            let n = unsafe { write(self.fd, rest.as_ptr().cast(), rest.len()) };
            if n <= 0 {
                break;
            }
            rest = &rest[n as usize..];
        }
        // Once renamed, the open file *is* `error.txt`: later records
        // append to it and their rename fails harmlessly.
        // SAFETY: both are NUL-terminated paths owned by `self`.
        unsafe {
            rename(self.pending.as_ptr(), self.report.as_ptr());
        }
    }
}

impl ReportFile {
    /// Ends a boot: closes the report and drops it if nothing was recorded.
    pub fn disarm(self) {
        // SAFETY: `arm` handed this fd over with `into_raw_fd` and
        // nothing else closes it.
        drop(unsafe { OwnedFd::from_raw_fd(self.fd) });
        // After a record the pending name is gone and this is a no-op.
        let pending = Path::new(std::ffi::OsStr::from_bytes(self.pending.as_bytes()));
        let _ = std::fs::remove_file(pending);
    }
}

/// Room for any line [`signal_line`] writes.
pub const SIGNAL_LINE_MAX: usize = 64;

/// Writes `nekomata crash: signal <n> <NAME>\n` into `buf` and returns
/// its length. Async-signal-safe: no formatting machinery, no allocation.
pub fn signal_line(sig: c_int, buf: &mut [u8; SIGNAL_LINE_MAX]) -> usize {
    let mut len = 0;
    let mut put = |bytes: &[u8]| {
        for &b in bytes {
            if len < buf.len() {
                buf[len] = b;
                len += 1;
            }
        }
    };
    put(b"nekomata crash: signal ");
    let mut digits = [0u8; 10];
    let mut n = sig.unsigned_abs();
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    put(&digits[start..]);
    if let Some(name) = signal_name(sig) {
        put(b" ");
        put(name);
    }
    put(b"\n");
    len
}

/// Lays a boot error out for the on-screen report: ASCII only (the
/// default font has no other glyphs), word-wrapped to `cols`, at most
/// `max_lines` lines.
pub fn boot_error_lines(text: &str, cols: usize, max_lines: usize) -> Vec<String> {
    let cols = cols.max(1);
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let ascii: String = paragraph
            .chars()
            .map(|c| {
                if c.is_ascii_graphic() || c == ' ' {
                    c
                } else {
                    '?'
                }
            })
            .collect();
        let mut line = String::new();
        for word in ascii.split_whitespace() {
            let mut word = word;
            if !line.is_empty() && line.len() + 1 + word.len() > cols {
                lines.push(std::mem::take(&mut line));
            }
            while word.len() > cols {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                let (head, tail) = word.split_at(cols);
                lines.push(head.to_string());
                word = tail;
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines.truncate(max_lines);
    lines
}

/// The signals the Android crash logger catches.
pub const CAUGHT_SIGNALS: [c_int; 5] = [4, 6, 7, 8, 11];

fn signal_name(sig: c_int) -> Option<&'static [u8]> {
    Some(match sig {
        4 => b"SIGILL",
        6 => b"SIGABRT",
        7 => b"SIGBUS",
        8 => b"SIGFPE",
        11 => b"SIGSEGV",
        _ => return None,
    })
}

fn remove_if_present(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arming_a_boot_removes_the_last_launchs_report() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("error.txt"), "panic: old").unwrap();
        let _report = ReportFile::arm(dir.path()).unwrap();
        assert!(!dir.path().join("error.txt").exists());
    }

    #[test]
    fn a_recorded_failure_lands_in_error_txt() {
        let dir = tempfile::tempdir().unwrap();
        let report = ReportFile::arm(dir.path()).unwrap();
        report.record(b"loading bundle game.neko: bad magic\n");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("error.txt")).unwrap(),
            "loading bundle game.neko: bad magic\n"
        );
    }

    #[test]
    fn the_abort_after_a_panic_adds_to_the_panic_text() {
        let dir = tempfile::tempdir().unwrap();
        let report = ReportFile::arm(dir.path()).unwrap();
        report.record(b"panic: boom\n");
        report.record(b"nekomata crash: signal 6 SIGABRT\n");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("error.txt")).unwrap(),
            "panic: boom\nnekomata crash: signal 6 SIGABRT\n"
        );
    }

    #[test]
    fn a_signal_line_names_the_signal() {
        let mut buf = [0u8; SIGNAL_LINE_MAX];
        let n = signal_line(11, &mut buf);
        assert_eq!(&buf[..n], b"nekomata crash: signal 11 SIGSEGV\n");
        let n = signal_line(64, &mut buf);
        assert_eq!(&buf[..n], b"nekomata crash: signal 64\n");
    }

    #[test]
    fn every_caught_signal_is_named() {
        let mut buf = [0u8; SIGNAL_LINE_MAX];
        let named: Vec<String> = CAUGHT_SIGNALS
            .iter()
            .map(|&sig| {
                let n = signal_line(sig, &mut buf);
                String::from_utf8_lossy(&buf[..n]).into_owned()
            })
            .collect();
        assert_eq!(
            named,
            [
                "nekomata crash: signal 4 SIGILL\n",
                "nekomata crash: signal 6 SIGABRT\n",
                "nekomata crash: signal 7 SIGBUS\n",
                "nekomata crash: signal 8 SIGFPE\n",
                "nekomata crash: signal 11 SIGSEGV\n",
            ]
        );
    }

    #[test]
    fn a_boot_error_wraps_to_the_screen_in_ascii() {
        let lines = boot_error_lines(
            "loading bundle game.neko: bad magic “NEKO”\nsecond line",
            20,
            3,
        );
        assert_eq!(
            lines,
            [
                "loading bundle",
                "game.neko: bad magic",
                "?NEKO?",
                "second line"
            ][..3]
        );
    }

    #[test]
    fn a_word_longer_than_a_line_is_split() {
        assert_eq!(boot_error_lines("abcdefghij", 4, 9), ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn a_clean_run_leaves_no_report_behind() {
        let dir = tempfile::tempdir().unwrap();
        ReportFile::arm(dir.path()).unwrap().disarm();
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_failed_boot_keeps_its_report_after_disarming() {
        let dir = tempfile::tempdir().unwrap();
        let report = ReportFile::arm(dir.path()).unwrap();
        report.record(b"no bundle\n");
        report.disarm();
        assert_eq!(
            std::fs::read_to_string(dir.path().join("error.txt")).unwrap(),
            "no bundle\n"
        );
    }
}
