//! The crash report file on Android: `error.txt` in the app's data
//! folder says why the last launch failed, so a player without adb can
//! still send it.

use std::ffi::{CString, c_int};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// The report players and developers look for.
pub const REPORT_FILE: &str = "error.txt";

/// Where a boot's report is written until something goes wrong.
const PENDING_FILE: &str = "error.txt.pending";

/// A boot's report file, opened up front so a signal handler can fill it.
/// Dropping it closes the file.
pub struct ReportFile {
    fd: OwnedFd,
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
            fd: file.into(),
        })
    }

    /// Appends `text` to the report and publishes it as `error.txt`.
    /// Async-signal-safe: only `write` and `rename`, no allocation.
    pub fn record(&self, text: &[u8]) {
        let mut rest = text;
        while !rest.is_empty() {
            // SAFETY: `fd` is this report's open file and `rest` is a
            // live slice of `rest.len()` bytes.
            let n = unsafe { libc::write(self.fd.as_raw_fd(), rest.as_ptr().cast(), rest.len()) };
            if n <= 0 {
                break;
            }
            rest = &rest[n as usize..];
        }
        // Once renamed, the open file *is* `error.txt`: later records
        // append to it and their rename fails harmlessly.
        // SAFETY: both are NUL-terminated paths owned by `self`.
        unsafe {
            libc::rename(self.pending.as_ptr(), self.report.as_ptr());
        }
    }

    /// Ends a boot: removes the report if nothing was recorded, and closes
    /// it (as dropping it does).
    pub fn disarm(self) {
        // After a record the pending name is gone and this is a no-op.
        let pending = Path::new(std::ffi::OsStr::from_bytes(self.pending.as_bytes()));
        let _ = std::fs::remove_file(pending);
    }
}

/// Room for any line [`signal_line`] writes.
/// That is the prefix, a 10-digit signal number or a name, and both
/// addresses at 16 hex digits.
pub const SIGNAL_LINE_MAX: usize = 96;

/// Writes `nekomata crash: signal <n> <NAME> pc=0x<pc> fault=0x<addr>\n`
/// into `buf` and returns its length. `pc` and `fault` are left out when
/// unknown (the handler couldn't read them). Async-signal-safe: no
/// formatting machinery, no allocation.
pub fn signal_line(
    sig: c_int,
    pc: Option<u64>,
    fault: Option<u64>,
    buf: &mut [u8; SIGNAL_LINE_MAX],
) -> usize {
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
    if let Some(pc) = pc {
        put(b" pc=0x");
        put_hex(pc, &mut put);
    }
    if let Some(fault) = fault {
        put(b" fault=0x");
        put_hex(fault, &mut put);
    }
    put(b"\n");
    len
}

/// Writes `v` as lowercase hex without leading zeros. Async-signal-safe.
fn put_hex(mut v: u64, put: &mut impl FnMut(&[u8])) {
    let mut digits = [0u8; 16];
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b"0123456789abcdef"[(v & 0xf) as usize];
        v >>= 4;
        if v == 0 {
            break;
        }
    }
    put(&digits[start..]);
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

/// The fatal signals the Android crash logger catches, with their names.
pub const CAUGHT_SIGNALS: [(c_int, &[u8]); 5] = [
    (libc::SIGILL, b"SIGILL"),
    (libc::SIGABRT, b"SIGABRT"),
    (libc::SIGBUS, b"SIGBUS"),
    (libc::SIGFPE, b"SIGFPE"),
    (libc::SIGSEGV, b"SIGSEGV"),
];

fn signal_name(sig: c_int) -> Option<&'static [u8]> {
    CAUGHT_SIGNALS
        .iter()
        .find(|&&(caught, _)| caught == sig)
        .map(|&(_, name)| name)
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

    fn line(sig: c_int) -> String {
        line_at(sig, None, None)
    }

    fn line_at(sig: c_int, pc: Option<u64>, fault: Option<u64>) -> String {
        let mut buf = [0u8; SIGNAL_LINE_MAX];
        let n = signal_line(sig, pc, fault, &mut buf);
        String::from_utf8_lossy(&buf[..n]).into_owned()
    }

    #[test]
    fn a_signal_line_locates_the_crash_with_pc_and_fault() {
        assert_eq!(
            line_at(11, Some(0x7b2a1c3d40), Some(0x14)),
            "nekomata crash: signal 11 SIGSEGV pc=0x7b2a1c3d40 fault=0x14\n"
        );
        assert_eq!(
            line_at(11, Some(0), Some(0)),
            "nekomata crash: signal 11 SIGSEGV pc=0x0 fault=0x0\n"
        );
    }

    #[test]
    fn a_signal_line_without_a_context_still_names_the_signal() {
        assert_eq!(line_at(6, None, None), "nekomata crash: signal 6 SIGABRT\n");
        assert_eq!(
            line_at(6, Some(0xabc), None),
            "nekomata crash: signal 6 SIGABRT pc=0xabc\n"
        );
    }

    #[test]
    fn the_longest_signal_lines_fit_the_buffer() {
        assert_eq!(
            line_at(c_int::MIN, Some(u64::MAX), Some(u64::MAX)),
            "nekomata crash: signal 2147483648 \
             pc=0xffffffffffffffff fault=0xffffffffffffffff\n"
        );
        assert_eq!(
            line_at(11, Some(u64::MAX), Some(u64::MAX)),
            "nekomata crash: signal 11 SIGSEGV \
             pc=0xffffffffffffffff fault=0xffffffffffffffff\n"
        );
    }

    #[test]
    fn a_signal_line_names_the_signal() {
        assert_eq!(
            line(libc::SIGSEGV),
            format!("nekomata crash: signal {} SIGSEGV\n", libc::SIGSEGV)
        );
        assert_eq!(line(64), "nekomata crash: signal 64\n");
    }

    #[test]
    fn the_crash_logger_catches_and_names_the_fatal_signals() {
        let named: Vec<String> = CAUGHT_SIGNALS.iter().map(|&(sig, _)| line(sig)).collect();
        assert_eq!(
            named,
            [
                format!("nekomata crash: signal {} SIGILL\n", libc::SIGILL),
                format!("nekomata crash: signal {} SIGABRT\n", libc::SIGABRT),
                format!("nekomata crash: signal {} SIGBUS\n", libc::SIGBUS),
                format!("nekomata crash: signal {} SIGFPE\n", libc::SIGFPE),
                format!("nekomata crash: signal {} SIGSEGV\n", libc::SIGSEGV),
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
