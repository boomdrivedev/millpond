//! A command holds the drive's store only while it reads or writes it: it
//! opens the store for one read or one write and shuts it after, so no
//! adapter, flume or sluice runs while millpond holds it
//! (a-millpond-command-opens-its-store-only-to-read-or-write-it). An
//! opening that finds the store held by another process tries again for
//! up to 30 seconds, weir's limit for a try
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::store::{DriveId, OpenError, OpenStore};
use weir_resident::sync::Attached;

use super::open::{self, store_id, Stores};

/// How long an opening waits for another process to let the store go.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long an opening waits between its tries of a held store.
const AGAIN: Duration = Duration::from_millis(250);

/// Opens the drive's store as [`open::open`] does, trying again while
/// another process holds it, for up to [`WAIT`]; then refuses naming the
/// store and that another process holds it.
pub async fn hold(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    tasks: &TaskTracker,
    stop: &CancellationToken,
) -> Result<OpenStore, String> {
    let until = Instant::now() + WAIT;
    loop {
        match open::open(state, drive, attached.clone(), tasks, stop.child_token()).await {
            Ok(store) => return Ok(store),
            Err(OpenError::Held(_)) if Instant::now() < until => {
                tokio::time::sleep(AGAIN).await;
            }
            Err(OpenError::Held(_)) => {
                return Err(format!(
                    "the store {} is held by another process, which still held it after {} seconds",
                    store_id(drive),
                    WAIT.as_secs()
                ))
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// Holds the drive's store for `act` alone: opens it as [`hold`] does,
/// gives it to `act`, and shuts it once `act` has answered, whatever its
/// answer, so the store is free again when this returns.
pub async fn holding<T>(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    tasks: &TaskTracker,
    stop: &CancellationToken,
    act: impl AsyncFnOnce(&OpenStore) -> Result<T, String>,
) -> Result<T, String> {
    let store = hold(state, drive, attached, tasks, stop).await?;
    let answer = act(&store).await;
    // The shut lets the store's own lock go even where LiveStore's is still
    // held, so the next opening is free whatever it answers.
    let _ = store.shut().await;
    answer
}

impl Stores {
    /// Holds `drive`'s store of this host for `act` alone ([`holding`]),
    /// attached where an account names the drive.
    pub async fn holding<T>(
        &self,
        drive: &DriveId,
        act: impl AsyncFnOnce(&OpenStore) -> Result<T, String>,
    ) -> Result<T, String> {
        holding(
            &self.state,
            drive,
            self.accounts.attached(drive),
            self.tasks(),
            self.stop(),
            act,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::store::drive::local;

    #[test]
    fn a_second_opening_waits_and_opens_once_the_first_shuts() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let first = hold(kit.state(), &local(), None, tasks, stop)
                .await
                .unwrap();
            let began = Instant::now();
            let drive = local();
            let (shut, second) = tokio::join!(
                async {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    first.shut().await
                },
                hold(kit.state(), &drive, None, tasks, stop),
            );
            shut.unwrap();
            let second = second.unwrap();
            let waited = began.elapsed();
            assert!(waited >= Duration::from_secs(5), "{waited:?}");
            assert!(waited < WAIT, "{waited:?}");
            assert_eq!(second.id(), "millpond_local");
        });
    }

    #[test]
    fn a_store_held_past_the_wait_is_refused_naming_it() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let _first = hold(kit.state(), &local(), None, tasks, stop)
                .await
                .unwrap();
            let began = Instant::now();
            let refused = hold(kit.state(), &local(), None, tasks, stop)
                .await
                .expect_err("the second opening was let in");
            assert!(began.elapsed() >= WAIT, "{:?}", began.elapsed());
            assert!(refused.contains("millpond_local"), "{refused}");
            assert!(refused.contains("another process"), "{refused}");
        });
    }

    #[test]
    fn holding_shuts_the_store_after_its_act() {
        kit::run(Setup::default(), |kit| async move {
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token());
            let id = holding(kit.state(), &local(), None, tasks, stop, async |store| {
                Ok(store.id().to_string())
            })
            .await
            .unwrap();
            assert_eq!(id, "millpond_local");
            let began = Instant::now();
            let again = hold(kit.state(), &local(), None, tasks, stop)
                .await
                .unwrap();
            assert_eq!(began.elapsed(), Duration::ZERO, "the store was still held");
            again.shut().await.unwrap();
        });
    }
}
