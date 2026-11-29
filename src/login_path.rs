//! Loads PATH from the user's login shell when no shell started Lynn, such as
//! when a terminal runs Lynn directly as its startup command. Without this,
//! Lynn inherits only the bare system PATH and can't find tools installed in
//! places like `~/.local/bin` or Homebrew.

use std::io::{self, ErrorKind, Read};
use std::os::fd::AsRawFd;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const MARKER: &str = "__LYNN_LOGIN_PATH__";
const TIMEOUT: Duration = Duration::from_secs(5);

/// Replaces PATH with the login shell's PATH if `SHLVL` is unset, which means
/// Lynn wasn't started from a shell. Call before any threads start.
pub fn load_if_started_without_shell() {
    if std::env::var_os("SHLVL").is_some() {
        return;
    }
    let Some(shell) = std::env::var_os("SHELL") else {
        return;
    };
    let shell = Path::new(&shell);
    if !shell.is_absolute() {
        return;
    }
    if let Some(path) = login_shell_path(shell) {
        std::env::set_var("PATH", path);
    }
}

/// Runs `shell` as an interactive login shell, so both its profile and rc
/// files apply, and returns the PATH it ends up with.
fn login_shell_path(shell: &Path) -> Option<String> {
    let script = format!("printf '{MARKER}%s{MARKER}' \"$PATH\"");
    let mut child = Command::new(shell)
        .args(["-l", "-i", "-c", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let output = read_stdout_until_deadline(&mut child, TIMEOUT)?;
    path_between_markers(&String::from_utf8_lossy(&output))
}

/// Drains `child`'s stdout while it runs so verbose startup files cannot fill
/// the pipe buffer and block until the timeout, without spawning any threads.
fn read_stdout_until_deadline(child: &mut Child, timeout: Duration) -> Option<Vec<u8>> {
    let mut stdout = child.stdout.take()?;
    let fd = stdout.as_raw_fd();
    let deadline = Instant::now() + timeout;
    let mut output = Vec::new();
    let mut buffer = [0u8; 4096];
    let kill_and_reap = |child: &mut Child| {
        let _ = child.kill();
        let _ = child.wait();
    };
    loop {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            kill_and_reap(child);
            return None;
        };
        let timeout_ms = remaining.as_millis().clamp(1, i32::MAX as u128) as i32;
        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
        if ready < 0 {
            if io::Error::last_os_error().kind() == ErrorKind::Interrupted {
                continue;
            }
            kill_and_reap(child);
            return None;
        }
        if ready == 0 {
            kill_and_reap(child);
            return None;
        }
        if (pfd.revents & (libc::POLLIN | libc::POLLHUP)) != 0 {
            match stdout.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => output.extend_from_slice(&buffer[..n]),
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(_) => {
                    kill_and_reap(child);
                    return None;
                }
            }
        } else {
            kill_and_reap(child);
            return None;
        }
    }
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Some(output),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                kill_and_reap(child);
                return None;
            }
        }
    }
}

/// Finds the PATH between the markers, ignoring anything the shell's startup
/// files printed around it.
fn path_between_markers(output: &str) -> Option<String> {
    let start = output.rfind(MARKER)?;
    let before = &output[..start];
    let open = before.rfind(MARKER)? + MARKER.len();
    let path = &output[open..start];
    (!path.is_empty()).then(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_is_read_between_markers_despite_startup_output() {
        let output = format!("welcome!\n{MARKER}/opt/homebrew/bin:/usr/bin{MARKER}");
        assert_eq!(
            path_between_markers(&output).as_deref(),
            Some("/opt/homebrew/bin:/usr/bin")
        );
        assert_eq!(path_between_markers("no markers"), None);
        assert_eq!(path_between_markers(&format!("{MARKER}{MARKER}")), None);
    }

    #[test]
    fn login_shell_path_reads_path_from_a_real_shell() {
        let path = login_shell_path(Path::new("/bin/sh")).expect("PATH from /bin/sh");
        assert!(path.contains("/usr/bin") || path.contains("/bin"));
    }

    #[test]
    fn large_stdout_does_not_fill_pipe_and_time_out() {
        // Emit 256 KiB (well over the OS pipe buffer) before the path markers.
        let script = format!(
            "dd if=/dev/zero bs=1024 count=256 2>/dev/null | tr '\\0' 'x'; printf '{MARKER}/custom/bin{MARKER}'"
        );
        let mut child = Command::new("/bin/sh")
            .args(["-c", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let output = read_stdout_until_deadline(&mut child, Duration::from_secs(5))
            .expect("should drain large stdout without timing out");
        assert_eq!(
            path_between_markers(&String::from_utf8_lossy(&output)).as_deref(),
            Some("/custom/bin")
        );
    }

    #[test]
    fn stalled_shell_times_out() {
        let mut child = Command::new("/bin/sh")
            .args(["-c", "sleep 5"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        assert!(read_stdout_until_deadline(&mut child, Duration::from_millis(50)).is_none());
    }
}
