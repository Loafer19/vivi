//! Small helpers shared across the app and plugins: clock formatting, string models
//! for Slint, and [`Task`], a background job polled from the UI thread.

use slint::{ModelRc, SharedString, VecModel};
use std::sync::mpsc::{channel, Receiver};

/// Whole seconds → "m:ss", or "h:mm:ss" from one hour up.
pub fn clock(s: i64) -> String {
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// Seconds → "HH:MM:SS", always zero-padded (side-panel chapter list).
/// File size for display, in binary units (KB = 1024 bytes, as the plugin catalog
/// shows them): "512 KB", "1.5 MB", "734 MB", "4.2 GB". Below 10 MB one decimal.
pub fn human_size(n: u64) -> String {
    const K: f64 = 1024.0;
    let n = n as f64;
    if n >= K * K * K {
        format!("{:.1} GB", n / (K * K * K))
    } else if n >= 10.0 * K * K {
        format!("{:.0} MB", n / (K * K))
    } else if n >= K * K {
        format!("{:.1} MB", n / (K * K))
    } else {
        format!("{:.0} KB", (n / K).ceil())
    }
}

pub fn hms(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

/// A Slint string list model from anything that converts to `SharedString`.
pub fn strings(v: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(Into::into).collect::<Vec<_>>(),
    ))
}

/// A [`std::process::Command`] for `program`. On Windows the child gets no console
/// window (`CREATE_NO_WINDOW`): release builds of Vivi are a GUI app without a console,
/// so every console tool it starts (ffmpeg, fpcalc, yt-dlp) would otherwise flash one,
/// and a Windows Terminal set to reuse windows would come to the front (#120).
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// True when an executable `name` is in `PATH` (with `.exe` on Windows). A plain file
/// lookup: nothing is spawned, so it is cheap enough for the UI thread at startup.
pub fn in_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| is_exe(&d.join(name))))
}

#[cfg(unix)]
fn is_exe(p: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_exe(p: &std::path::Path) -> bool {
    p.with_extension("exe").is_file() || p.is_file()
}

/// A one-shot background job: [`Task::spawn`] runs `f` on a thread, [`Task::poll`]
/// (called from a UI timer) yields its result once. Dropping or [`Task::cancel`]ling it
/// discards a result that has not arrived yet.
pub struct Task<T> {
    rx: Option<Receiver<T>>,
}

impl<T> Default for Task<T> {
    fn default() -> Self {
        Task { rx: None }
    }
}

impl<T: Send + 'static> Task<T> {
    pub fn spawn(f: impl FnOnce() -> T + Send + 'static) -> Self {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        Task { rx: Some(rx) }
    }
}

impl<T> Task<T> {
    /// The result, once, if it has arrived.
    pub fn poll(&mut self) -> Option<T> {
        let v = self.rx.as_ref()?.try_recv().ok()?;
        self.rx = None;
        Some(v)
    }

    /// Whether a result is still awaited.
    pub fn is_running(&self) -> bool {
        self.rx.is_some()
    }

    /// Stop waiting; a late result is dropped.
    pub fn cancel(&mut self) {
        self.rx = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(0), "0 KB");
        assert_eq!(human_size(1000), "1 KB");
        assert_eq!(human_size(1536 * 1024), "1.5 MB");
        assert_eq!(human_size(734 << 20), "734 MB");
        assert_eq!(human_size(4_509_715_660), "4.2 GB");
    }

    #[cfg(unix)]
    #[test]
    fn in_path_finds_executables_only() {
        assert!(in_path("sh"));
        assert!(!in_path("vivi-no-such-program-0x5f3a"));
    }

    #[test]
    fn clock_formats() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(65), "1:05");
        assert_eq!(clock(3725), "1:02:05");
        assert_eq!(hms(3725.9), "01:02:05");
    }

    #[test]
    fn task_yields_once() {
        let mut t = Task::spawn(|| 7);
        assert!(t.is_running());
        let mut got = None;
        for _ in 0..200 {
            if let Some(v) = t.poll() {
                got = Some(v);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(got, Some(7));
        assert!(!t.is_running());
        assert_eq!(t.poll(), None);
    }
}
