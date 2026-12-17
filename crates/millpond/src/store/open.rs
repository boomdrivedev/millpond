//! The opening of millpond's store for a drive: the store's folder in
//! millpond's state, the account whose `host.toml` names the drive, and
//! the store's one table, opened through weir-resident as every tool of the
//! family opens its store
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive).

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use livestore_schema::query_builder::OnConflict;
use livestore_schema::{
    Column, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement, Table,
};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{CallLabels, HostKey, KeyError, KeyName, KeyStore};
use weir_resident::check::Spoken;
use weir_resident::store::{Build, DriveId, Folders, OpenError, OpenStore, Opening, STORES};
use weir_resident::sync::{Attached, AttachedTokens};

use super::drive::LOCAL;
use super::{MAKERS, SPOKEN};
use crate::events::{self, v1, v2, v3, v4, v5};
use crate::host::xdg;

/// The store's name: a drive's store is `millpond_<drive>`.
pub const STORE: &str = "millpond";

/// The file of each account's folder that attaches the host to it, as
/// flume writes it.
pub const HOST_TOML: &str = "host.toml";

/// The first word of each call the host signs to the cloud, as flume's
/// attach names it.
const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call the host signs to the cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// millpond's state folder: `$XDG_STATE_HOME/millpond`, else
/// `~/.local/state/millpond`.
pub fn state_folder() -> PathBuf {
    xdg("XDG_STATE_HOME", ".local/state").join("millpond")
}

/// The folder of the drive's store in millpond's state folder `state`:
/// `stores/millpond_<drive>/`.
pub fn folder(state: &Path, drive: &DriveId) -> PathBuf {
    state.join(STORES).join(store_id(drive))
}

/// The store's id, `millpond_<drive>`.
pub fn store_id(drive: &DriveId) -> String {
    format!("{STORE}_{}", drive.as_str())
}

/// millpond's store as the cloud speaks it, given beside its schema at each
/// opening of every build of millpond, so weir checks each event of a
/// commit as the cloud would check its push: the versions [`SPOKEN`] lists,
/// the generated check, and [`MAKERS`]. weir refuses an event of a version
/// [`SPOKEN`] does not list, naming the version, and commits nothing of
/// its commit.
pub fn spoken() -> Spoken {
    Spoken {
        versions: SPOKEN,
        check: events::check,
        makers: MAKERS,
    }
}

/// The host's credential store, reached at each ask for a sync token and
/// at no other time, so no opening, and no store with no backend, reads
/// it.
struct HostCredentials;

impl KeyStore for HostCredentials {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        weir_attach::credential_store()?.keep(name, key)
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        weir_attach::credential_store()?.read(name)
    }
}

/// Where the host's attachments lie, as boom, sluice, flume and timber
/// find them: flume's accounts folder, each account's `host.toml` in a
/// folder of its own (a-hosts-attachment-lies-in-flumes-configuration-folder),
/// with the store of the host's key.
#[derive(Clone)]
pub struct Accounts {
    folder: PathBuf,
    keys: Arc<dyn KeyStore + Send + Sync>,
}

impl Accounts {
    /// The accounts of the folder `folder`, with the host's credential
    /// store.
    pub fn at(folder: &Path) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Arc::new(HostCredentials),
        }
    }

    /// The accounts of the folder `folder`, whose host's key `keys` keeps:
    /// a test's own, which reaches no credential store of the host.
    pub fn with_keys(folder: &Path, keys: Arc<dyn KeyStore + Send + Sync>) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys,
        }
    }

    /// The accounts folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The `host.toml` that names `drive`: the first of the accounts, in
    /// the order of their folders' names, that reads and names it; none
    /// for the drive `local`, or where none names it.
    pub fn naming(&self, drive: &DriveId) -> Option<PathBuf> {
        if drive.as_str() == LOCAL {
            return None;
        }
        let mut folders: Vec<PathBuf> = std::fs::read_dir(&self.folder)
            .ok()?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        folders.sort();
        folders
            .into_iter()
            .map(|folder| folder.join(HOST_TOML))
            .find(|path| {
                matches!(weir_attach::read_attachment(path), Ok(Some(attachment))
                    if attachment.drives.iter().any(|named| named.id == drive.as_str()))
            })
    }

    /// What attaches `drive`'s store to its object, where a `host.toml`
    /// names it: none otherwise, and the store has no backend. weir syncs
    /// the store only where that file also lists millpond's store among
    /// the drive's stores, and gives it no backend otherwise
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn attached(&self, drive: &DriveId) -> Option<Attached> {
        let host_toml = self.naming(drive)?;
        let labels = CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
            .expect("the host's calls' labels are labels");
        let tokens = AttachedTokens::new(&host_toml, self.keys.clone(), labels);
        Some(Attached {
            host_toml,
            tokens: Arc::new(tokens),
        })
    }
}

/// The accounts folder of flume's configuration: `flume/accounts/` under
/// `$XDG_CONFIG_HOME`, else under `~/.config`.
pub fn accounts_folder() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("flume/accounts")
}

/// The store's one table: each event, by its sequence, with its name and
/// its arguments, which every read of the inbox takes in sequence.
pub static ACTS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("acts")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("name"))
        .column(Column::json("args"))
});

/// The row of the event `e`, named `name`, at its place in the store's
/// log: its sequence, its name and its arguments, replacing the row it
/// finds there, so an event read again leaves one row.
fn act<E: Serialize>(
    name: &str,
    e: &E,
    context: &MaterializeContext<'_>,
) -> Result<SqlStatement, MaterializeError> {
    let args = serde_json::to_value(e).map_err(|e| MaterializeError::Other(e.to_string()))?;
    ACTS.query()
        .insert([
            ("seq", json!(context.event.seq_num.global)),
            ("name", json!(name)),
            ("args", args),
        ])
        .on_conflict(&["seq"], OnConflict::Replace)
        .as_sql()
        .map(SqlStatement::from)
        .map_err(|e| MaterializeError::Other(e.to_string()))
}

/// The store's LiveStore schema, not yet built: its one table, `acts`,
/// and the materializer of each event, which writes the event's row
/// (tables-are-livestores-wherever-they-are-read). weir adds the table
/// that names the build at each opening, and builds it.
pub fn schema() -> SchemaBuilder {
    Schema::builder()
        .table(ACTS.clone())
        .materialize::<v1::CaptureTaken, _>(|e, c| act("v1.CaptureTaken", &e, c))
        .materialize::<v1::CapturesImported, _>(|e, c| act("v1.CapturesImported", &e, c))
        .materialize::<v1::ItemClosed, _>(|e, c| act("v1.ItemClosed", &e, c))
        .materialize::<v1::ItemSent, _>(|e, c| act("v1.ItemSent", &e, c))
        .materialize::<v1::SendLanded, _>(|e, c| act("v1.SendLanded", &e, c))
        .materialize::<v1::SettingsSet, _>(|e, c| act("v1.SettingsSet", &e, c))
        .materialize::<v2::SendRead, _>(|e, c| act("v2.SendRead", &e, c))
        .materialize::<v3::CaptureRead, _>(|e, c| act("v3.CaptureRead", &e, c))
        .materialize::<v3::CursorMoved, _>(|e, c| act("v3.CursorMoved", &e, c))
        .materialize::<v4::ItemHanded, _>(|e, c| act("v4.ItemHanded", &e, c))
        .materialize::<v5::CaptureOffered, _>(|e, c| act("v5.CaptureOffered", &e, c))
        .materialize::<v5::CaptureTaken, _>(|e, c| act("v5.CaptureTaken", &e, c))
}

/// The build that fills each store's tables on this host: the revision
/// and the build that `build.rs` names for `millpond --version`, so a
/// host's first opening after a release builds its tables again from the
/// store's own log
/// (every-copy-of-a-stores-tables-names-the-build-that-filled-them,
/// a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
pub fn build() -> Build {
    Build::new(env!("MILLPOND_REVISION"), env!("MILLPOND_BUILD"))
}

/// The folders millpond gives weir at each opening: its state folder
/// `state` as both its data folder and its state folder, so each store
/// lies in `stores/` of the state folder whatever its backend.
/// `a-history-that-only-its-host-holds-lives-in-the-data-folder` binds
/// flume, sluice, timber and weir, and not millpond.
pub fn folders(state: &Path) -> Folders {
    Folders {
        data: state.to_path_buf(),
        state: state.to_path_buf(),
    }
}

/// Opens the drive's store, `stores/millpond_<drive>/` of `state`, through
/// weir-resident on the current runtime, speaking `spoken` with
/// [`schema`] and [`build`], attached through `attached` where a
/// `host.toml` names the drive, and with no backend otherwise. Its end runs on `tasks`, when
/// `stop` is cancelled or the store is shut.
pub async fn open(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    spoken: Spoken,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(
        &folders(state),
        STORE,
        drive.as_str(),
        schema(),
        spoken,
        build(),
    );
    opening.attached = attached;
    weir_resident::store::open(opening, tasks, stop).await
}

/// Where a command opens its drive's store: millpond's state folder,
/// flume's accounts, and the runtime that `main` builds, whose handle the
/// store's calls block on, so the rest of the crate stays synchronous.
#[derive(Clone)]
pub struct Stores {
    pub state: PathBuf,
    pub accounts: Accounts,
    /// The versions every store opens speaking, against which weir checks
    /// each event before it commits it: [`spoken`] in every build of
    /// millpond, and others only where one of this crate's unit tests
    /// gives them.
    spoken: Spoken,
    runtime: Handle,
    tasks: TaskTracker,
    stop: CancellationToken,
}

impl Stores {
    /// The stores of this host: millpond's state folder and flume's
    /// accounts as the environment places them, on `runtime`.
    pub fn new(runtime: Handle) -> Stores {
        Stores::at(&state_folder(), Accounts::at(&accounts_folder()), runtime)
    }

    /// The stores of the state folder `state` and the accounts `accounts`,
    /// on `runtime`.
    pub fn at(state: &Path, accounts: Accounts, runtime: Handle) -> Stores {
        Stores {
            state: state.to_path_buf(),
            accounts,
            spoken: spoken(),
            runtime,
            tasks: TaskTracker::new(),
            stop: CancellationToken::new(),
        }
    }

    /// The same stores, each opened speaking `spoken` in place of
    /// [`spoken`]. Only this crate's unit tests reach it, to commit events
    /// of a version [`SPOKEN`] does not list yet; no build of millpond has
    /// it.
    #[cfg(test)]
    pub(crate) fn speaking(mut self, spoken: Spoken) -> Stores {
        self.spoken = spoken;
        self
    }

    /// The versions each store opens speaking.
    pub fn spoken(&self) -> Spoken {
        self.spoken
    }

    /// The tasks each store's end runs on.
    pub fn tasks(&self) -> &TaskTracker {
        &self.tasks
    }

    /// The token whose cancel shuts every store opened here.
    pub fn stop(&self) -> &CancellationToken {
        &self.stop
    }

    /// Runs `future` to its end on the stores' runtime, from a thread
    /// outside it.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}

/// Each row of `acts`, in sequence, as LiveStore's leader reads it now: the
/// event's sequence, its name and its arguments.
pub fn acts(store: &OpenStore) -> Result<Vec<(u64, String, Value)>, String> {
    let leader = store
        .leader()
        .ok_or_else(|| format!("the store {} is shut", store.id()))?;
    let rows = leader
        .query("select seq, name, args from acts order by seq")
        .map_err(|error| format!("the store {} could not be read: {error}", store.id()))?;
    rows.into_iter()
        .map(|row| {
            let seq = row["seq"]
                .as_u64()
                .ok_or_else(|| format!("the store {} holds an act of no sequence", store.id()))?;
            let name = row["name"].as_str().unwrap_or_default().to_string();
            let args = match &row["args"] {
                Value::String(text) => serde_json::from_str(text).map_err(|error| {
                    format!("the act {seq} of the store {}: {error}", store.id())
                })?,
                other => other.clone(),
            };
            Ok((seq, name, args))
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use livestore_schema::EventInput;
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::sync::Backend;

    use super::*;
    use crate::events::Event;
    use crate::store::drive::{local, LOCAL};
    use crate::store::SPEAKS_EVERY_VERSION;

    /// The drive's store of the kit's state folder, speaking each version
    /// of the schema, so a test commits any of its events.
    pub(crate) async fn opened(
        kit: &Kit,
        drive: &DriveId,
        attached: Option<Attached>,
    ) -> OpenStore {
        open(
            kit.state(),
            drive,
            attached,
            SPEAKS_EVERY_VERSION,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// The first example of the schema's file of the event `name`,
    /// `v<N>.<Name>`, in the pinned published copy, read as the event. It
    /// reads the copy, so it fails outside the devenv shell.
    pub(crate) fn example(name: &str) -> EventInput {
        let (version, event) = name.split_once('.').unwrap();
        let path = crate::store::check::schema()
            .unwrap_or_else(|why| panic!("{why}"))
            .join(format!("{version}/{event}.schema.json"));
        let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        Event::read(name, file["examples"][0].clone())
            .unwrap()
            .input()
            .unwrap()
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host to the cloud at an origin that refuses every connection for
    /// `drives`, each listing millpond's store.
    pub(crate) fn attach(accounts: &Path, account: &str, drives: &[&str]) {
        attach_listing(accounts, account, drives, &[STORE]);
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host to the cloud at an origin that refuses every connection for
    /// `drives`, each listing the stores `stores`.
    pub(crate) fn attach_listing(accounts: &Path, account: &str, drives: &[&str], stores: &[&str]) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: drives
                .iter()
                .map(|id| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: None,
                    stores: stores.iter().map(|store| (*store).to_string()).collect(),
                })
                .collect(),
            tools: Default::default(),
        };
        weir_attach::write_attachment(&folder.join(HOST_TOML), &attachment).unwrap();
    }

    #[test]
    fn the_store_of_a_drive_is_its_folder_of_millponds_state() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            assert_eq!(store.id(), "millpond_local");
            assert_eq!(store.folder(), kit.state().join("stores/millpond_local"));
            assert_eq!(store.folder(), folder(kit.state(), &local()));
            let family = DriveId::new("family").unwrap();
            assert_eq!(
                folder(kit.state(), &family),
                kit.state().join("stores/millpond_family")
            );
            assert_eq!(store_id(&family), "millpond_family");
        });
    }

    #[test]
    fn a_store_opened_again_keeps_its_events() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            store.commit(vec![example("v1.SettingsSet")]).await.unwrap();
            assert_eq!(acts(&store).unwrap().len(), 1);
            store.shut().await.unwrap();
            drop(store);

            let again = opened(&kit, &local(), None).await;
            let kept = acts(&again).unwrap();
            assert_eq!(kept.len(), 1, "{kept:?}");
            let (seq, name, args) = &kept[0];
            assert_eq!(*seq, 1);
            assert_eq!(name, "v1.SettingsSet");
            assert_eq!(args["text"], "limit = 4096\n");
            assert_eq!(args["host"], "deneb");
        });
    }

    #[test]
    fn each_event_is_a_row_of_acts_in_sequence() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            store
                .commit(events::NAMES.iter().map(|name| example(name)).collect())
                .await
                .unwrap();
            let names: Vec<(u64, String)> = acts(&store)
                .unwrap()
                .into_iter()
                .map(|(seq, name, _)| (seq, name))
                .collect();
            let expected: Vec<(u64, String)> = (1..)
                .zip(events::NAMES.iter().map(|name| name.to_string()))
                .collect();
            assert_eq!(names, expected);
        });
    }

    /// A store opened as every build of millpond opens it speaks the
    /// versions [`SPOKEN`] lists alone: a commit of a version 1 event and a
    /// `v2.SendRead` is refused naming the store, the event and version 2,
    /// and the store holds neither
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks,
    /// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
    #[test]
    fn a_commit_of_an_unspoken_version_commits_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let store = open(
                kit.state(),
                &local(),
                None,
                spoken(),
                kit.tasks().tracker(),
                kit.tasks().token().child_token(),
            )
            .await
            .unwrap();
            let refused = store
                .commit(vec![example("v1.SettingsSet"), example("v2.SendRead")])
                .await
                .expect_err("a version 2 event was committed")
                .to_string();
            assert!(refused.contains("millpond_local"), "{refused}");
            assert!(refused.contains("v2.SendRead"), "{refused}");
            assert!(refused.contains("version 2"), "{refused}");
            assert!(acts(&store).unwrap().is_empty());
        });
    }

    #[test]
    fn the_drive_local_has_no_backend_whatever_an_account_names() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            attach(accounts.folder(), "acc-a", &[LOCAL, "d1"]);
            assert_eq!(accounts.naming(&local()), None);
            let store = opened(&kit, &local(), accounts.attached(&local())).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    #[test]
    fn a_drive_syncs_through_the_first_account_that_names_it() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            let (d1, d2) = (DriveId::new("d1").unwrap(), DriveId::new("d2").unwrap());
            assert_eq!(accounts.naming(&d1), None, "no account is attached yet");
            attach(accounts.folder(), "acc-c", &["d1", "d2"]);
            attach(accounts.folder(), "acc-b", &["d2"]);
            attach(accounts.folder(), "acc-a", &["d3"]);
            std::fs::create_dir_all(accounts.folder().join("acc-0")).unwrap();
            std::fs::write(
                accounts.folder().join("acc-0").join(HOST_TOML),
                "not toml [",
            )
            .unwrap();
            assert_eq!(
                accounts.naming(&d1),
                Some(accounts.folder().join("acc-c").join(HOST_TOML))
            );
            assert_eq!(
                accounts.naming(&d2),
                Some(accounts.folder().join("acc-b").join(HOST_TOML))
            );
            let attached = accounts.attached(&d2).expect("acc-b attaches d2");
            assert_eq!(
                attached.host_toml,
                accounts.folder().join("acc-b").join(HOST_TOML)
            );
        });
    }

    /// An account that names the drive and lists only other tools' stores
    /// for it gives millpond's store no backend
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    #[test]
    fn a_drive_whose_stores_list_no_millpond_has_no_backend() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            attach_listing(accounts.folder(), "acc-a", &["d1"], &["flume", "sluice"]);
            let d1 = DriveId::new("d1").unwrap();
            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    #[test]
    fn a_drive_no_account_names_has_no_backend() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("accounts"));
            attach(accounts.folder(), "acc-a", &["d1"]);
            let d4 = DriveId::new("d4").unwrap();
            assert_eq!(accounts.naming(&d4), None);
            let store = opened(&kit, &d4, accounts.attached(&d4)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }
}
