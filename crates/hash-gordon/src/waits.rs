use std::io::{self, Read};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::clock::Deadline;

pub(crate) const QUICK: Duration = Duration::from_secs(30);
pub(crate) const SCAN: Duration = Duration::from_mins(10);
const LARGEST_SAID: u64 = 1 << 20;
const POLL: Duration = Duration::from_millis(10);

type Drained = JoinHandle<io::Result<Vec<u8>>>;

pub(crate) fn status(command: &mut Command, limit: Duration) -> io::Result<ExitStatus> {
    waited(&mut command.spawn()?, limit)
}

pub(crate) fn output(command: &mut Command, limit: Duration) -> io::Result<Output> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    finished(command.spawn()?, limit)
}

pub(crate) fn finished(mut child: Child, limit: Duration) -> io::Result<Output> {
    let (said, complained) = (drained(child.stdout.take()), drained(child.stderr.take()));
    let status = waited(&mut child, limit)?;
    Ok(Output { status, stdout: joined(said)?, stderr: joined(complained)? })
}

fn drained(pipe: Option<impl Read + Send + 'static>) -> Drained {
    thread::spawn(move || {
        let mut all = Vec::new();
        pipe.map(|pipe| pipe.take(LARGEST_SAID).read_to_end(&mut all)).transpose()?;
        Ok(all)
    })
}

fn joined(said: Drained) -> io::Result<Vec<u8>> {
    said.join().map_err(|_| io::Error::other("the reader stopped"))?
}

fn waited(child: &mut Child, limit: Duration) -> io::Result<ExitStatus> {
    let until = Deadline::after(limit);
    while !until.passed() {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        thread::sleep(POLL);
    }
    stopped(child)
}

fn stopped(child: &mut Child) -> io::Result<ExitStatus> {
    child.kill()?;
    child.wait()?;
    Err(io::Error::new(io::ErrorKind::TimedOut, "it did not finish in time"))
}

#[cfg(test)]
#[cfg(unix)]
#[cfg(not(miri))]
mod tests {
    use std::process::Command;
    use std::time::Duration;

    use super::{QUICK, output, status};
    use crate::clock::Deadline;

    #[test]
    fn what_a_program_says_is_kept_with_how_it_ended() {
        let mut command = Command::new("sh");
        command.args(["-c", "printf out; printf err >&2; exit 3"]);
        let done = output(&mut command, QUICK).expect("ran");
        assert_eq!(done.status.code(), Some(3));
        assert_eq!((done.stdout, done.stderr), (b"out".to_vec(), b"err".to_vec()));
    }

    #[test]
    fn a_program_that_does_not_finish_is_stopped() {
        let mut command = Command::new("sleep");
        command.arg("5");
        let late = Deadline::after(Duration::from_secs(4));
        let error = status(&mut command, Duration::from_millis(100)).expect_err("too long");
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert!(!late.passed(), "stopped long before the program would have ended");
    }
}
