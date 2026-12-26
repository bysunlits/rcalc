use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const V1_INPUT: &str = include_str!("../../labs/lab1-rcalc/v1_input.txt");
const V1_EXPECTED: &str = include_str!("../../labs/lab1-rcalc/v1_expected.txt");

struct ReplSession {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout_rx: Receiver<Vec<u8>>,
    stderr_handle: Option<JoinHandle<String>>,
}

impl ReplSession {
    fn spawn() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rcalc"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("failed to spawn rcalc binary");

        let stdin = child.stdin.take();
        let mut stdout = child.stdout.take().expect("failed to open stdout");
        let stderr = child.stderr.take().expect("failed to open stderr");

        let (tx, stdout_rx) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            let mut total = 0usize;
            while total < 1024 * 1024 {
                match stdout.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        total += n;
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let stderr_handle = thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = stderr.take(1024 * 1024).read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        });

        Self {
            child,
            stdin,
            stdout_rx,
            stderr_handle: Some(stderr_handle),
        }
    }

    fn send_line(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().expect("stdin already closed");
        writeln!(stdin, "{line}").expect("failed to write line to stdin");
        stdin.flush().expect("failed to flush stdin");
    }

    fn read_output(&self, first_timeout: Duration, idle_timeout: Duration) -> Option<String> {
        let first_chunk = match self.stdout_rx.recv_timeout(first_timeout) {
            Ok(chunk) => chunk,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return None,
        };

        let mut bytes = first_chunk;
        let max_deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < max_deadline {
            match self.stdout_rx.recv_timeout(idle_timeout) {
                Ok(chunk) => bytes.extend_from_slice(&chunk),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
            }
        }
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn finish_and_collect(mut self, timeout: Duration) -> (ExitStatus, String, String) {
        drop(self.stdin.take());

        let status = wait_with_timeout(&mut self.child, timeout)
            .expect("rcalc timed out (check `exit` / EOF handling)");

        let mut stdout_bytes = Vec::new();
        while let Ok(chunk) = self.stdout_rx.recv_timeout(Duration::from_millis(100)) {
            stdout_bytes.extend_from_slice(&chunk);
        }
        let stdout = String::from_utf8_lossy(&stdout_bytes).into_owned();
        let stderr = self
            .stderr_handle
            .take()
            .map(|h| h.join().expect("stderr reader panicked"))
            .unwrap_or_default();

        (status, stdout, stderr)
    }
}

impl Drop for ReplSession {
    fn drop(&mut self) {
        drop(self.stdin.take());
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn wait_with_timeout(child: &mut Child, timeout: Duration) -> Option<ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait().expect("failed to poll child status") {
            Some(status) => return Some(status),
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
}

fn strip_prompts(mut line: &str) -> &str {
    while let Some(rest) = line.strip_prefix("> ") {
        line = rest;
    }
    line
}

/// 启动后在未输入任何内容前，stdout 必须立刻刷新出精确的 `> `（无换行）。
#[test]
fn test_prompt_flushed_before_input() {
    let session = ReplSession::spawn();
    let prompt = session
        .read_output(Duration::from_secs(1), Duration::from_millis(50))
        .expect("no prompt flushed before reading stdin: did you forget `io::stdout().flush()`?");

    assert_eq!(prompt, "> ", "prompt must be exact `> ` without newline");
}

/// REPL 必须持续循环处理多轮连续输入（不依赖 `exit`）。
#[test]
fn test_repl_multi_turn_interaction() {
    let mut session = ReplSession::spawn();
    let _ = session.read_output(Duration::from_secs(1), Duration::from_millis(50));

    session.send_line("12 + 34");
    let turn1 = session
        .read_output(Duration::from_secs(1), Duration::from_millis(80))
        .unwrap_or_default();

    session.send_line("6 * 7");
    let turn2 = session
        .read_output(Duration::from_secs(1), Duration::from_millis(80))
        .unwrap_or_default();

    assert_eq!((turn1.as_str(), turn2.as_str()), ("46\n> ", "42\n> "));
}

/// 输入 `exit` 必须以退出码 0 干净退出且无 stderr 报错。
#[test]
fn test_exit_command_exits_cleanly() {
    let mut session = ReplSession::spawn();
    session.send_line("exit");
    let (status, stdout, stderr) = session.finish_and_collect(Duration::from_secs(5));

    assert!(
        status.success() && stderr.is_empty(),
        "expected exit code 0 and empty stderr on `exit`, got {status:?}\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// 端到端黄金文件回归测试：完整执行 `v1_input.txt` 并与 `v1_expected.txt` 对齐。
#[test]
fn test_v1_golden_file_acceptance() {
    let mut session = ReplSession::spawn();
    {
        let stdin = session.stdin.as_mut().expect("stdin missing");
        stdin
            .write_all(V1_INPUT.as_bytes())
            .expect("failed to write v1_input.txt");
        stdin.flush().expect("failed to flush stdin");
    }
    let (status, stdout, stderr) = session.finish_and_collect(Duration::from_secs(5));

    assert!(
        status.success(),
        "expected exit code 0 for v1_input.txt, got {status:?}\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    let actual_lines: Vec<&str> = stdout
        .lines()
        .map(strip_prompts)
        .filter(|line| !line.is_empty())
        .collect();
    let expected_lines: Vec<&str> = V1_EXPECTED.lines().collect();

    assert_eq!(
        actual_lines, expected_lines,
        "output mismatch against v1_expected.txt\nraw stdout:\n{stdout}"
    );
}
