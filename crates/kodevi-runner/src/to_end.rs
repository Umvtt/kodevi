//! Runs a program to its end with all its input given at once, for the
//! Alıştırmalar checks. Blocking: call it off the UI thread.

use std::io;
use std::thread;
use std::time::{Duration, Instant};

use futures_channel::mpsc::TryRecvError;

use crate::{Event, Exit, PythonError, Run, Spec};

/// How a run given to [`run_to_end`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// It ended by itself (with an error or not).
    Finished,
    /// It ran longer than the time it was given and was stopped.
    TimedOut,
    /// It printed more than it was allowed to and was stopped.
    TooMuchOutput,
    /// It used more memory than the limit and was stopped.
    MemoryLimit,
}

/// What a program did when run to its end.
#[derive(Debug, Clone, PartialEq)]
pub struct Finished {
    /// Everything it printed (stdout), with `\r\n` turned into `\n`.
    pub output: String,
    /// The unhandled error it stopped with, if any.
    pub error: Option<PythonError>,
    /// How many times it called `input()`.
    pub inputs_wanted: usize,
    pub ending: Ending,
    /// The exit code, when it ended by itself.
    pub code: Option<i32>,
}

impl Finished {
    /// It called `input()` more times than it was given lines.
    pub fn wanted_more_input(&self, given: usize) -> bool {
        self.inputs_wanted > given
            && self
                .error
                .as_ref()
                .is_some_and(|error| error.kind == "EOFError")
    }
}

/// Runs `spec`, giving it the lines of `input` at once and then the end of
/// the input, so an extra `input()` raises `EOFError`. The program is
/// stopped after `limit`, or once it has printed `max_output` bytes.
pub fn run_to_end(
    spec: &Spec,
    input: &[String],
    limit: Duration,
    max_output: usize,
) -> io::Result<Finished> {
    let (mut run, mut events) = Run::start(spec)?;
    for line in input {
        // A program that ends before reading all its lines closes the pipe;
        // that is not an error of the check.
        if run.send_line(line).is_err() {
            break;
        }
    }
    run.end_input();
    let deadline = Instant::now() + limit;
    let mut output = String::new();
    let mut error = None;
    let mut inputs_wanted = 0;
    let mut stopped_for = None;
    // A stopped program still sends its exit; wait for it a little longer.
    let hard_deadline = deadline + Duration::from_secs(5);
    loop {
        match events.try_recv() {
            Ok(Event::Output(text)) => {
                if stopped_for.is_none() {
                    output.push_str(&text);
                    if output.len() > max_output {
                        stopped_for = Some(Ending::TooMuchOutput);
                        run.stop();
                    }
                }
            }
            Ok(Event::WaitingForInput { .. }) => inputs_wanted += 1,
            Ok(Event::Error(found)) => error = Some(found),
            Ok(Event::Exited(exit)) => {
                return Ok(finished(
                    output,
                    error,
                    inputs_wanted,
                    stopped_for,
                    exit,
                    max_output,
                ));
            }
            Ok(_) => {}
            Err(TryRecvError::Closed) => {
                return Err(io::Error::other("the run ended without an exit"));
            }
            Err(TryRecvError::Empty) => {
                let now = Instant::now();
                if stopped_for.is_none() && now >= deadline {
                    stopped_for = Some(Ending::TimedOut);
                    run.stop();
                } else if now >= hard_deadline {
                    return Err(io::Error::other("the run did not stop"));
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

fn finished(
    mut output: String,
    error: Option<PythonError>,
    inputs_wanted: usize,
    stopped_for: Option<Ending>,
    exit: Exit,
    max_output: usize,
) -> Finished {
    let ending = match stopped_for {
        Some(ending) => ending,
        None if exit.memory_limit => Ending::MemoryLimit,
        None => Ending::Finished,
    };
    if output.len() > max_output {
        let mut end = max_output;
        while !output.is_char_boundary(end) {
            end -= 1;
        }
        output.truncate(end);
    }
    Finished {
        output: output.replace("\r\n", "\n"),
        error,
        inputs_wanted,
        ending,
        code: if ending == Ending::Finished {
            exit.code
        } else {
            None
        },
    }
}
