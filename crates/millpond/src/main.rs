//! The `millpond` command line: one caller of the core, printing what a
//! program reads as JSON.

use std::io::{self, BufRead};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use jiff::Timestamp;
use serde_json::Value;
use weir_capture::CameIn;
use weir_sign::SshKeygen;

use millpond::host::{HostConfig, Inbox};
use millpond::resident;
use millpond::run;
use millpond::settings::owner::{self, Named};
use millpond::settings::save::{Owner, Save};
use millpond::state;
use millpond::store::drive::{command_drive, read_drive};
use millpond::store::kept::Kept;
use millpond::store::ledger;
use millpond::store::open::Stores;
use millpond::take::Taker;
use millpond::{boom, clock, curation, cut, items, settings, status, tick, updates};

const VERSION: &str = concat!(
    "revision ",
    env!("MILLPOND_REVISION"),
    ", built by ",
    env!("MILLPOND_BUILD")
);

#[derive(Parser)]
#[command(name = "millpond", version = VERSION, about = "The inbox for events that should change a repository's work")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Which drive's inbox: the drive's store holds it.
#[derive(Args, Clone)]
struct Which {
    /// The drive, else MILLPOND_DRIVE, else `local`
    #[arg(long)]
    drive: Option<String>,
    /// The limit in bytes, in place of the settings'
    #[arg(long)]
    limit: Option<usize>,
}

#[derive(Subcommand)]
enum Command {
    /// The intake: take capture-contract lines on standard input, or
    /// run a declared adapter (--run) or import (--import), and print
    /// weir-report/2 last
    Land {
        #[command(flatten)]
        which: Which,
        /// The folder the lines' raw files are in
        #[arg(long, conflicts_with_all = ["run", "import"])]
        raw_dir: Option<PathBuf>,
        /// Run the one adapter this declaration file declares, as a run
        #[arg(long, conflicts_with = "import")]
        run: Option<PathBuf>,
        /// Take weir's import lines on standard input
        #[arg(long)]
        import: bool,
    },
    /// Run one adapter of the inbox on this host, as its settings say
    Run {
        adapter: String,
        #[command(flatten)]
        which: Which,
    },
    /// One pass over the inbox on this host: due adapters, offers that
    /// wait, landings, and on the policy's host, the one that the settings
    /// name, else the one that sorted last, each due rule's item closed and
    /// sent and each new intent of a passed batch proposed in Boom
    Tick {
        #[command(flatten)]
        which: Which,
    },
    /// Keep millpond running on this computer, in the foreground: hold the
    /// inbox of each drive that its host.toml files list, look at each as
    /// something comes and at least once a minute, and start a tick where
    /// something is due
    Host,
    /// Each adapter's status on this host, the policy's, and the count and
    /// age of unmoved signals by source
    Status {
        #[command(flatten)]
        which: Which,
        /// Print JSON (the only form)
        #[arg(long)]
        json: bool,
    },
    /// The drive and its inbox's items, with their signals, weight, briefs
    /// and sends, and each repository where a closed item still starts work
    Items {
        #[command(flatten)]
        which: Which,
        /// Print JSON (the only form)
        #[arg(long)]
        json: bool,
    },
    /// Each signal with no standing move, the oldest first, with its words
    Signals {
        /// The drive, else MILLPOND_DRIVE, else `local`
        #[arg(long)]
        drive: Option<String>,
        /// The signals with no standing move (the only list)
        #[arg(long)]
        unmoved: bool,
        /// Read them for a sort: first take the words that wait, for 60
        /// seconds at the most, and name each that could not be taken.
        /// Without it nothing is taken and nothing is waited for
        #[arg(long)]
        take: bool,
        /// When the sort was asked for, as an RFC 3339 time: what was
        /// captured after it is named for the next sort
        #[arg(long, requires = "take", value_name = "TIME")]
        pressed_at: Option<Timestamp>,
        /// Print JSON alone. Without it, standard error also says in words
        /// what is not in the list and why
        #[arg(long)]
        json: bool,
    },
    /// Take a curation run's file of moves: refuse it whole naming each
    /// wrong entry, or write its moves as one batch, which stands, and
    /// propose its new intents in Boom where this host is the one that may
    Curate {
        /// The run's file, one JSON object of its six lists
        file: PathBuf,
        /// The drive, else MILLPOND_DRIVE, else `local`
        #[arg(long)]
        drive: Option<String>,
        /// The curation run that writes the batch, by its place's id
        #[arg(long)]
        run: String,
        /// Print JSON (the only form)
        #[arg(long)]
        json: bool,
    },
    /// The updates that a repository takes by itself in a day: how many each
    /// has had, and what waits for a person, or, with --take, take all that
    /// waits of one repository
    Updates {
        /// The drive, else MILLPOND_DRIVE, else `local`
        #[arg(long)]
        drive: Option<String>,
        /// Take each update of this repository that waits, so that the next
        /// tick on the policy's host starts it
        #[arg(long)]
        take: Option<String>,
        /// Print JSON (the only form)
        #[arg(long)]
        json: bool,
    },
    /// The drive's settings as recorded, or, with --set, record a file's
    /// settings whole
    Settings {
        /// The drive, else MILLPOND_DRIVE, else `local`
        #[arg(long)]
        drive: Option<String>,
        /// Record this file's text whole as the drive's settings, once they
        /// read. In a drive of an account its owner signs it with a touch
        #[arg(long)]
        set: Option<PathBuf>,
        /// The file of the security key that signs this save, in place of the
        /// one that timber names
        #[arg(long, requires = "set")]
        key: Option<PathBuf>,
        /// Print JSON (the only form)
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if matches!(cli.command, Command::Host) {
        return host();
    }
    // The process's one runtime, its flavour chosen here
    // (the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock):
    // the drive's store runs on its threads while main's thread blocks on
    // each of the store's calls.
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("millpond: the runtime could not be built: {error}");
            return ExitCode::from(1);
        }
    };
    let stores = Stores::new(runtime.handle().clone());
    let answer = command(cli.command, &stores);
    // The one end of every command, whatever it answered: the runtime drops
    // as main returns, before weir could take the record of a read of the
    // host's key out of `children/`.
    if let Err(running) = stores.end() {
        eprintln!("millpond: the read of the host's key did not end: {running}");
    }
    match answer {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("millpond: {}", why.replace('\n', " "));
            ExitCode::from(1)
        }
    }
}

/// Runs `millpond host` on a resident's runtime, until a signal ends it.
fn host() -> ExitCode {
    let runtime = match weir_resident::tasks::runtime(resident::BLOCKING) {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("millpond: the runtime could not be built: {error}");
            return ExitCode::from(1);
        }
    };
    match runtime.block_on(resident::host()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("millpond: {}", why.replace('\n', " "));
            ExitCode::from(1)
        }
    }
}

/// The drive's inbox `which` names, this host's configuration, and its
/// machine; a drive of no drive's form is refused before anything is read.
fn reach(which: &Which) -> Result<(Inbox, HostConfig, String), String> {
    reach_drive(which.drive.as_deref())
}

/// The inbox of the drive `drive` names, this host's configuration, and
/// its machine.
fn reach_drive(drive: Option<&str>) -> Result<(Inbox, HostConfig, String), String> {
    let drive = command_drive(drive)?;
    let host = HostConfig::load()?;
    let machine = host.machine()?;
    Ok((Inbox::of(drive), host, machine))
}

/// The inbox that a read of the drive `drive` names reaches, the drive
/// that the read takes, and this host's machine. The text may be the
/// drive's name, so it is not refused for its form. A drive that this host
/// does not keep is refused, and no store is made.
fn reach_read(stores: &Stores, drive: Option<&str>) -> Result<(Inbox, Kept, String), String> {
    let machine = HostConfig::load()?.machine()?;
    let kept = stores.kept(&read_drive(drive))?;
    Ok((Inbox::of(kept.drive.clone()), kept, machine))
}

fn stdin_lines() -> Result<Vec<String>, String> {
    io::stdin()
        .lock()
        .lines()
        .collect::<Result<_, _>>()
        .map_err(|error| format!("standard input: {error}"))
}

fn command(command: Command, stores: &Stores) -> Result<Value, String> {
    match command {
        Command::Land {
            which,
            raw_dir,
            run: declaration,
            import,
        } => {
            let (inbox, host, machine) = reach(&which)?;
            let taker = Taker {
                inbox: &inbox,
                stores,
                machine: &machine,
                limit: which.limit,
            };
            let report = if let Some(path) = declaration {
                let declared = run::declared(&path, None)?
                    .ok_or_else(|| format!("{} declares no adapter", path.display()))?;
                run::by_hand(&taker, &host, &taker.settings()?, &declared)?.report
            } else if import {
                taker.import(&stdin_lines()?)?
            } else {
                taker
                    .take_lines(&stdin_lines()?, raw_dir.as_deref(), CameIn::Intake)?
                    .finish(true)
            };
            Ok(serde_json::from_str(&report.to_json()).map_err(|e| e.to_string())?)
        }
        Command::Run { adapter, which } => {
            let (inbox, host, machine) = reach(&which)?;
            let taker = Taker {
                inbox: &inbox,
                stores,
                machine: &machine,
                limit: which.limit,
            };
            let settings = taker.settings_from_source()?;
            let ran = run::configured(&taker, &host, &settings, &adapter)?;
            if let Some(why) = &ran.without_trust {
                eprintln!("millpond: `{adapter}` ran without trust: {why}");
            }
            Ok(serde_json::from_str(&ran.report.to_json()).map_err(|e| e.to_string())?)
        }
        Command::Tick { which } => {
            let (inbox, host, machine) = reach(&which)?;
            let _turn = state::turn(&inbox.state)?;
            let taker = Taker {
                inbox: &inbox,
                stores,
                machine: &machine,
                limit: which.limit,
            };
            tick::tick(&taker, &host, boom::program().as_deref())
        }
        Command::Host => Err("millpond host prints no answer".into()),
        Command::Status { which, .. } => {
            let (inbox, kept, machine) = reach_read(stores, which.drive.as_deref())?;
            if kept.stored {
                status::status(stores, &inbox, &machine)
            } else {
                status::unstored(&inbox, &machine)
            }
        }
        Command::Settings {
            drive, set, key, ..
        } => match set {
            Some(path) => {
                let (inbox, _, machine) = reach_drive(drive.as_deref())?;
                let text = std::fs::read_to_string(&path)
                    .map_err(|error| format!("{}: {error}", path.display()))?;
                let save = Save {
                    drive: &inbox.drive,
                    text: &text,
                    host: &machine,
                    at: &clock::stamp(),
                };
                let owner = Owner {
                    named: &|| match &key {
                        Some(path) => Ok(Named::file(path)),
                        None => owner::asked(&owner::timber()),
                    },
                    keys: &SshKeygen::default(),
                    holders: &|| Ok(Box::new(ledger::read(stores, &inbox.drive)?)),
                };
                settings::save::save(stores, save, &owner)
            }
            None => {
                let (_, kept, _) = reach_read(stores, drive.as_deref())?;
                let read = stores.read_kept(&kept)?;
                Ok(settings::answer(
                    kept.drive.as_str(),
                    read.settings.as_ref(),
                ))
            }
        },
        Command::Items { which, .. } => {
            let (_, kept, _) = reach_read(stores, which.drive.as_deref())?;
            items::items(stores, &kept)
        }
        Command::Signals {
            drive,
            unmoved,
            take,
            pressed_at,
            json,
        } => {
            if !unmoved {
                return Err("signals lists the unmoved signals alone: write `--unmoved`".into());
            }
            let (inbox, kept, machine) = reach_read(stores, drive.as_deref())?;
            if !take {
                return curation::signals(stores, &kept);
            }
            let taker = Taker {
                inbox: &inbox,
                stores,
                machine: &machine,
                limit: None,
            };
            let answer = cut::cut(&taker, &kept, pressed_at, cut::WITHIN)?;
            if !json {
                for said in cut::said(&answer) {
                    eprintln!("millpond: {}", said.replace('\n', " "));
                }
            }
            Ok(answer)
        }
        Command::Curate {
            file, drive, run, ..
        } => {
            let (_, kept, machine) = reach_read(stores, drive.as_deref())?;
            let text = std::fs::read_to_string(&file)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            curation::curate(stores, &kept, &machine, &text, &run)
        }
        Command::Updates { drive, take, .. } => match take {
            Some(repository) => {
                let (inbox, _, machine) = reach_drive(drive.as_deref())?;
                let taker = Taker {
                    inbox: &inbox,
                    stores,
                    machine: &machine,
                    limit: None,
                };
                updates::take(&taker, &repository)
            }
            None => {
                let (_, kept, _) = reach_read(stores, drive.as_deref())?;
                updates::updates(stores, &kept)
            }
        },
    }
}

/// `millpond --version` names the revision the binary was built from and the
/// build that made it, and no version of millpond
/// (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
/// Each test reads clap's answer through the parser, with no process
/// started, and compares it with what the same build was given.
#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    /// The text of clap's version display for `millpond <flag>`, once the
    /// parse has ended with it and would exit 0.
    fn version_display(flag: &str) -> String {
        match Cli::try_parse_from(["millpond", flag]) {
            Ok(_) => panic!("`millpond {flag}` parsed as a command"),
            Err(error) => {
                assert_eq!(error.kind(), ErrorKind::DisplayVersion, "`millpond {flag}`");
                assert_eq!(error.exit_code(), 0, "`millpond {flag}`");
                error.to_string()
            }
        }
    }

    #[test]
    fn version_line_names_the_revision_and_the_build() {
        let build = env!("MILLPOND_BUILD");
        assert!(build.starts_with("rustc "), "{build}");
        assert!(build.contains(" for "), "{build}");
        assert_eq!(
            version_display("--version"),
            format!(
                "millpond revision {}, built by {build}\n",
                env!("MILLPOND_REVISION")
            )
        );
    }

    #[test]
    fn version_short_flag_prints_the_same_line() {
        assert_eq!(version_display("-V"), version_display("--version"));
    }

    #[test]
    fn version_line_names_no_version() {
        let version = env!("CARGO_PKG_VERSION");
        for flag in ["--version", "-V"] {
            let line = version_display(flag);
            assert!(!line.contains(version), "{line:?} holds {version}");
        }
    }
}
