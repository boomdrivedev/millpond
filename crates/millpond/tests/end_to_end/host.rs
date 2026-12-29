//! `millpond host` end to end: words that a member offers are taken with
//! nobody calling a command, a second one names the first and ends, and one
//! that ended at a signal goes on where it was (millpond-host).

use std::fs::{self, File};
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::common::World;
use crate::offers::palette;

const NOW: &str = "2026-12-15T09:10:00Z";

/// How long a test waits for a step of the resident, which is less than
/// the minute at which it ticks whatever comes.
const STEP: Duration = Duration::from_secs(40);

/// A running `millpond host`, killed where its test ends before it.
struct Host(Child);

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Host {
    /// Starts it in `world`, its log in `out/<log>`, and waits until it
    /// says that it starts.
    fn start(world: &World, log: &str) -> Host {
        fs::create_dir_all(world.path("out")).unwrap();
        let file = File::create(world.path("out").join(log)).unwrap();
        let host = Host(
            world
                .command(&["host"], NOW, &[])
                .stderr(file)
                .spawn()
                .unwrap(),
        );
        until("start", || world.out(log).unwrap().contains(": starts"));
        host
    }

    /// Ends it at SIGTERM.
    fn end(mut self) -> ExitStatus {
        let pid = self.0.id().to_string();
        let sent = Command::new("/bin/kill").args(["-TERM", &pid]).status();
        assert!(sent.unwrap().success());
        let mut ended = None;
        until("end", || {
            ended = self.0.try_wait().unwrap();
            ended.is_some()
        });
        ended.unwrap()
    }
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + STEP;
    while !done() {
        assert!(Instant::now() < end, "no {what} came");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// How many captures the drive `local` holds.
fn taken(world: &World) -> usize {
    let events = world.events();
    let takes = events.iter().filter(|name| *name == "v5.CaptureTaken");
    takes.count()
}

#[test]
fn words_are_taken_with_nobody_calling() {
    let world = World::new("");
    world.own(&[("local", None)]);
    let host = Host::start(&world, "first.log");
    world.offer(palette());
    until("take of the offer", || taken(&world) == 1);

    // A command reads through the resident, which leads the store.
    let status = world.json(&["status", "--drive", "local", "--json"], NOW, "");
    assert_eq!(status["offers"], json!([]), "{status}");

    let second = world.millpond(&["host"], NOW, "");
    assert_eq!(second.status.code(), Some(1));
    let said = String::from_utf8_lossy(&second.stderr);
    assert!(said.contains(&format!("pid {}", host.0.id())), "{said}");

    assert!(host.end().success());
    let log = world.out("first.log").unwrap();
    assert_eq!(log.matches("took 1 offer").count(), 1, "{log}");
    assert!(log.contains("ends: signal SIGTERM"), "{log}");

    // What came while none ran is taken at the next start, and nothing twice.
    let mut later = palette();
    later["delivery"] = json!("dlv-0d1c2b3a4f5e6d7c8b9a0f1e2d3c4b5a");
    world.offer(later);
    let host = Host::start(&world, "second.log");
    until("take of the later offer", || taken(&world) == 2);
    assert!(host.end().success());
    let log = world.out("second.log").unwrap();
    assert!(!log.contains("ended with no line"), "{log}");
}
