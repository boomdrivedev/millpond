//! The log of `millpond host`: one line for each thing that a tick did, and
//! one line for each cause of a failure as long as the cause stands, so a
//! drive that fails each minute for one cause has one line of it.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::sync::{Mutex, PoisonError};

use time::format_description::well_known::Rfc3339;
use weir_resident::tasks::Clock;

use super::NAME;

pub struct Log {
    out: Mutex<Box<dyn Write + Send>>,
    clock: Clock,
    /// The causes that stand, by what failed.
    standing: Mutex<BTreeMap<String, BTreeSet<String>>>,
}

impl Log {
    pub fn new(out: Box<dyn Write + Send>, clock: Clock) -> Log {
        Log {
            out: Mutex::new(out),
            clock,
            standing: Mutex::default(),
        }
    }

    /// Writes one line, dated as weir dates a resident's own lines.
    pub fn line(&self, words: &str) {
        let at = self.clock.now().replace_nanosecond(0);
        let at = at.unwrap_or_else(|_| self.clock.now());
        let at = at.format(&Rfc3339).unwrap_or_default();
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        // A log that takes no line leaves nowhere to say so.
        let _ = writeln!(out, "{at} {NAME}: {words}").and_then(|()| out.flush());
    }

    /// Takes `failures` as all that fails now of `what`: writes a line of
    /// each whose cause does not stand already, and forgets each earlier
    /// cause that is not among them.
    pub fn fails(&self, what: &str, failures: &[String]) {
        let now: BTreeSet<String> = failures.iter().map(|words| cause(words)).collect();
        let before = {
            let mut standing = self.standing.lock().unwrap_or_else(PoisonError::into_inner);
            if now.is_empty() {
                standing.remove(what)
            } else {
                standing.insert(what.to_string(), now)
            }
        };
        let mut said = before.unwrap_or_default();
        for words in failures {
            if said.insert(cause(words)) {
                self.line(&format!("{what}: {words}"));
            }
        }
    }
}

/// The cause that a failure's `words` name: their first clause, without
/// the parts that differ at each try, a time and a temporary folder's name.
/// weir gives a sync's last error, which can change from try to try, in a
/// later clause.
fn cause(words: &str) -> String {
    let first = words.split("; ").next().unwrap_or(words);
    first
        .split_whitespace()
        .map(|word| {
            let time = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
            if time::OffsetDateTime::parse(time, &Rfc3339).is_ok() {
                return "<time>".to_string();
            }
            word.split('/')
                .map(|part| {
                    if part.starts_with(".tmp") {
                        "<temporary>"
                    } else {
                        part
                    }
                })
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io;
    use std::sync::Arc;

    use weir_resident::kit::{self, Setup};

    use super::*;

    /// A log's output that the test reads.
    #[derive(Clone, Default)]
    pub(crate) struct Kept(Arc<Mutex<Vec<u8>>>);

    impl Kept {
        /// Each line, without its time and the resident's name.
        pub(crate) fn lines(&self) -> Vec<String> {
            String::from_utf8(self.0.lock().unwrap().clone())
                .unwrap()
                .lines()
                .map(|line| line.split_once("millpond host: ").unwrap().1.to_string())
                .collect()
        }
    }

    impl Write for Kept {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_cause_is_written_once_while_it_stands() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let log = Log::new(Box::new(kept.clone()), kit.clock());
            let refused =
                "the copy is behind; the sync's last error, at 2026-01-01T00:00:00Z: no route";
            let refused_later =
                "the copy is behind; the sync's last error, at 2026-01-01T00:01:00Z: timed out";
            log.fails("the drive d1", &[refused.into()]);
            log.fails("the drive d1", &[refused_later.into()]);
            log.fails("the drive d2", &[refused.into()]);
            log.fails("the drive d1", &[refused.into(), "no boom".into()]);
            assert_eq!(
                kept.lines(),
                [
                    format!("the drive d1: {refused}"),
                    format!("the drive d2: {refused}"),
                    "the drive d1: no boom".to_string(),
                ]
            );
            // Once the cause has gone, its return is news again.
            log.fails("the drive d1", &[]);
            log.fails("the drive d1", &["no boom".into()]);
            assert_eq!(kept.lines().len(), 4);
        });
    }

    #[test]
    fn a_time_and_a_temporary_folder_make_no_new_cause() {
        assert_eq!(
            cause("/var/T/.tmpAb12Cd/raw: gone at 2026-01-01T00:00:00Z,"),
            cause("/var/T/.tmpZz98Yx/raw: gone at 2026-01-01T09:30:00Z,"),
        );
        assert_ne!(cause("family--1's send: no"), cause("family--2's send: no"));
    }
}
