use std::io::{self, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PULSE: Duration = Duration::from_millis(20);

pub struct Finished {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub fn run(command: &mut Command, limit: Duration, stopped: &AtomicBool) -> io::Result<Option<Finished>> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let stdout = child.stdout.take().map(drain);
    let stderr = child.stderr.take().map(drain);
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > limit || stopped.load(Ordering::Relaxed) {
            stop(&mut child);
            return Ok(None);
        }
        thread::sleep(PULSE);
    };
    Ok(Some(Finished { success: status.success(), stdout: text(stdout), stderr: text(stderr) }))
}

fn drain(mut pipe: impl Read + Send + 'static) -> JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

fn text(reader: Option<JoinHandle<Vec<u8>>>) -> String {
    let bytes = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn stop(child: &mut Child) {
    if cfg!(unix) {
        let _ = Command::new("pkill").args(["-KILL", "-P", &child.id().to_string()]).status();
    }
    let _ = child.kill();
    let _ = child.wait();
}
