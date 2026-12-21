use anyhow::{Context, Result, bail};
use std::{
    io::Read,
    process::{Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub fn run(command: &mut Command, seconds: u64, limit: usize) -> Result<Output> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Could not start the required executable")?;
    fn collect(mut stream: impl Read, limit: usize) -> std::io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut block = [0; 8192];
        loop {
            let count = stream.read(&mut block)?;
            if count == 0 {
                return Ok(bytes);
            }
            let remaining = (limit + 1).saturating_sub(bytes.len());
            bytes.extend_from_slice(&block[..count.min(remaining)]);
        }
    }
    let stdout = child.stdout.take().context("Missing stdout pipe")?;
    let stderr = child.stderr.take().context("Missing stderr pipe")?;
    let (stdout_tx, stdout_rx) = mpsc::channel();
    let (stderr_tx, stderr_rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = stdout_tx.send(collect(stdout, limit));
    });
    thread::spawn(move || {
        let _ = stderr_tx.send(collect(stderr, limit));
    });
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("Command timed out.");
        }
        thread::sleep(Duration::from_millis(5));
    };
    let stdout = stdout_rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .context("Could not read stdout")??;
    let stderr = stderr_rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .context("Could not read stderr")??;
    if stdout.len() > limit || stderr.len() > limit {
        bail!("Command output exceeded its limit.");
    }
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}
