use anyhow::{Context, Result, bail};
use std::{
    io::Read,
    process::{Command, Output, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

static DEADLINE: OnceLock<Instant> = OnceLock::new();
static CANCEL: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn cancel(_: libc::c_int) {
    CANCEL.store(true, Ordering::Relaxed);
}

pub fn start(seconds: u64) {
    DEADLINE.get_or_init(|| Instant::now() + Duration::from_secs(seconds));
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGINT, cancel as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, cancel as *const () as libc::sighandler_t);
    }
}

pub fn check() -> Result<()> {
    if CANCEL.load(Ordering::Relaxed) {
        bail!("Audit cancelled. Resume from the saved checkpoint.")
    }
    if DEADLINE.get().is_some_and(|t| Instant::now() >= *t) {
        bail!("Audit timed out. Resume from the saved checkpoint.")
    }
    Ok(())
}

fn stop(child: &mut std::process::Child) {
    #[cfg(unix)]
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

pub fn answer() -> Result<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut answer = String::new();
        let _ = tx.send(std::io::stdin().read_line(&mut answer).map(|_| answer));
    });
    loop {
        check()?;
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(answer) => return Ok(answer?),
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => bail!("Approval input unavailable. No access granted."),
        }
    }
}

pub fn run(command: &mut Command, seconds: u64, limit: usize) -> Result<Output> {
    check()?;
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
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
    let local = Instant::now() + Duration::from_secs(seconds);
    let deadline = DEADLINE.get().copied().unwrap_or(local).min(local);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline || CANCEL.load(Ordering::Relaxed) {
            stop(&mut child);
            check()?;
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
