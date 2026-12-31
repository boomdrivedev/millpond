//! The opening of millpond's store for a drive: the store's folder in
//! millpond's state, the account whose `host.toml` names the drive, and
//! the store's two tables, opened through weir-resident as every tool of
//! the family opens its store
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive). The
//! tables are LiveStore tables that the materializers make from the
//! store's events alone: `acts`, each event by its sequence; `held`, each
//! key whose capture the read lays, with the write that holds it; and
//! `offers`, each offer of a member's words by its key, answered only by
//! the write that holds a capture of its key
//! (tables-are-livestores-wherever-they-are-read,
//! words-the-control-plane-takes-are-offered-to-the-inbox).

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use livestore_schema::query_builder::OnConflict;
use livestore_schema::{
    Column, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue,
    Table, UnknownEventHandling,
};
use serde::Serialize;
use serde_json::{json, Map, Value};
use tokio::runtime::Handle;
use tokio::sync::OnceCell;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{
    AttachmentError, CallLabels, HostDrives, HostFacts, HostKey, KeyError, KeyName, KeyStore, Runs,
    ACCOUNTS,
};
use weir_resident::check::Spoken;
use weir_resident::children::{Children, Halt};
use weir_resident::hosts::OpeningFacts;
use weir_resident::store::{Build, DriveId, Folders, OpenError, OpenStore, Opening, STORES};
use weir_resident::sync::{Attached, AttachedTokens};
use weir_resident::tasks::{StillRunning, Tasks};
use weir_signals::Place;

use super::drive::LOCAL;
use super::hold::PULL_WAIT;
use super::read::Offered;
use super::{IDENTIFIERS, MAKERS, SPEAKS, WRITTEN};
use crate::events::{self, v1};
use crate::host::xdg;

/// The store's name: a drive's store is `millpond_<drive>`.
pub const STORE: &str = "millpond";

/// The first word of each call the host signs to the cloud, as flume's
/// attach names it.
pub(super) const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call the host signs to the cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// The most children that run at one time. The read of the host's key is
/// the one child started here, and weir runs it beside this limit.
const ONE_READ: usize = 1;

/// The most that a command waits at its end for its reads of the host's
/// key: longer than weir takes to end a child, its grace of 2 seconds and
/// at most 5 more once it is killed.
const READS_END_WITHIN: Duration = Duration::from_secs(10);

/// The child call that a read of the host's key goes through, made from
/// this process's children: the children themselves in every build of
/// millpond, and a stand-in for the credential store's program only where
/// one of this crate's unit tests gives one.
type ThroughChildren = fn(Children) -> Arc<dyn Runs>;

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
/// commit as the cloud would check its push: the events [`SPEAKS`] names,
/// the generated builder of their checkers, and [`MAKERS`]. weir refuses an event that
/// [`SPEAKS`] does not name, naming the event, and commits nothing of its
/// commit.
pub fn spoken() -> Spoken {
    Spoken {
        names: SPEAKS,
        checker: events::checker,
        makers: MAKERS,
    }
}

/// The host's credential store, reached at each ask for a sync token and
/// at no other time, so no opening, and no store with no backend, reads
/// it. A read runs the credential store's program through weir's child
/// call, as a child of this process recorded in millpond's state folder,
/// and ends at weir's limit or once the store shuts
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call,
/// no-wait-on-another-tool-holds-a-resident-past-its-bounds).
struct HostCredentials {
    state: PathBuf,
    /// The tasks that own the children, which [`Accounts::end_reads`]
    /// stops.
    tasks: Tasks,
    through: ThroughChildren,
    children: OnceCell<Children>,
}

impl HostCredentials {
    /// This process's children, owned at the first read of a key, once the
    /// opened store has made the state folder, and held for each later one.
    async fn children(&self) -> Result<Children, KeyError> {
        self.children
            .get_or_try_init(|| async { Children::own(&self.state, &self.tasks, ONE_READ).await })
            .await
            .cloned()
            .map_err(|error| KeyError::Store {
                run: "the read of the host's key".into(),
                why: format!("could not start a child: {error}"),
            })
    }
}

impl KeyStore for HostCredentials {
    /// Refused: millpond attaches no host, so it keeps no key.
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Err(KeyError::Store {
            run: "millpond".into(),
            why: "reads the host's key and keeps none".into(),
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(async move {
            let runs = (self.through)(self.children().await?);
            weir_attach::credential_store(runs, halt)
                .await?
                .read(name, halt)
                .await
        })
    }
}

/// Where the host's `host.toml` files lie, as boom, sluice, flume and
/// timber find them: flume's configuration folder, with each account's
/// `host.toml` in a folder of its own under `accounts/`
/// (a-hosts-attachment-lies-in-flumes-configuration-folder) and the host's
/// own at its top, with the store of the host's key. weir reads them all,
/// by its one reading
/// (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml).
#[derive(Clone)]
pub struct Accounts {
    configuration: PathBuf,
    folder: PathBuf,
    keys: Arc<dyn KeyStore + Send + Sync>,
    /// The tasks that own each read of the host's key.
    reads: Tasks,
    /// The source of each store's sync tokens in place of the host's own
    /// ask of the cloud, where one of this crate's unit tests gives one.
    #[cfg(test)]
    tokens: Option<Arc<dyn weir_resident::sync::Tokens>>,
}

impl Accounts {
    /// The accounts of the configuration folder `configuration`, with the
    /// host's credential store, each read of which is a child recorded in
    /// millpond's state folder `state`.
    pub fn at(configuration: &Path, state: &Path) -> Accounts {
        Accounts::reading(configuration, state, |children| Arc::new(children))
    }

    /// The accounts as [`Accounts::at`] gives them, each read of the host's
    /// key going through `through`.
    fn reading(configuration: &Path, state: &Path, through: ThroughChildren) -> Accounts {
        let reads = Tasks::new();
        let keys = HostCredentials {
            state: state.to_path_buf(),
            tasks: reads.clone(),
            through,
            children: OnceCell::new(),
        };
        Accounts {
            reads,
            ..Accounts::with_keys(configuration, Arc::new(keys))
        }
    }

    /// The accounts as [`Accounts::at`] gives them for a resident, which
    /// owns its `children` already: each read of the host's key is one of
    /// them and ends with them. One process owns its children once, since a
    /// second owner would take the first's children for its own.
    pub fn of_resident(configuration: &Path, state: &Path, children: Children) -> Accounts {
        let keys = HostCredentials {
            state: state.to_path_buf(),
            tasks: Tasks::new(),
            through: |children| Arc::new(children),
            children: OnceCell::new_with(Some(children)),
        };
        Accounts::with_keys(configuration, Arc::new(keys))
    }

    /// The accounts of the configuration folder `configuration`, whose
    /// host's key `keys` keeps: a test's own, which reaches no credential
    /// store of the host.
    pub fn with_keys(configuration: &Path, keys: Arc<dyn KeyStore + Send + Sync>) -> Accounts {
        Accounts {
            configuration: configuration.to_path_buf(),
            folder: configuration.join(ACCOUNTS),
            keys,
            reads: Tasks::new(),
            #[cfg(test)]
            tokens: None,
        }
    }

    /// The same accounts, whose stores sync with the tokens that `tokens`
    /// gives: a stand-in for the cloud takes them, and answers no ask for
    /// one.
    #[cfg(test)]
    pub(crate) fn given(mut self, tokens: Arc<dyn weir_resident::sync::Tokens>) -> Accounts {
        self.tokens = Some(tokens);
        self
    }

    /// Stops each read of the host's key and waits until its process has
    /// ended and its record is gone from `children/`, for at most
    /// [`READS_END_WITHIN`]. It returns at once where no read runs, and no
    /// read starts after it.
    async fn end_reads(&self) -> Result<(), StillRunning> {
        self.reads.stop(READS_END_WITHIN).await
    }

    /// The accounts' folder, `accounts/` of the configuration folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Every drive that the host's `host.toml` files list, and each file
    /// that does not read, as weir reads them
    /// (host-toml-lists-every-drive-the-host-keeps).
    pub fn drives(&self) -> Result<HostDrives, AttachmentError> {
        weir_attach::read_host_drives(&self.configuration)
    }

    /// The account's `host.toml` that names `drive`: the first of the
    /// accounts, in the order of their folders' names, that reads and
    /// names it; none for the drive `local`, for a drive of the host's own
    /// file, where none names it, or where the accounts cannot be listed.
    pub fn naming(&self, drive: &DriveId) -> Option<PathBuf> {
        if drive.as_str() == LOCAL {
            return None;
        }
        self.drives()
            .ok()?
            .drives
            .into_iter()
            .find(|kept| kept.id == drive.as_str())?
            .account
            .map(|account| account.host_toml)
    }

    /// Whether an account holds `drive`, or why that is not known: a file that
    /// does not read may be the one that names the drive's account.
    pub fn holds(&self, drive: &DriveId) -> Result<bool, String> {
        if drive.as_str() == LOCAL {
            return Ok(false);
        }
        let listed = self.drives().map_err(|why| why.to_string())?;
        if let Some(kept) = listed.drives.iter().find(|kept| kept.id == drive.as_str()) {
            return Ok(kept.account.is_some());
        }
        match listed.unread.first() {
            None => Ok(false),
            Some(unread) => Err(format!(
                "whether an account holds the drive {} is not known: {unread}",
                drive.as_str()
            )),
        }
    }

    /// What attaches `drive`'s store to its object, where a `host.toml`
    /// names it: none otherwise, and the store has no backend. weir syncs
    /// the store only where that file also lists millpond's store among
    /// the drive's stores, and gives it no backend otherwise
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn attached(&self, drive: &DriveId) -> Option<Attached> {
        let host_toml = self.naming(drive)?;
        #[cfg(test)]
        if let Some(tokens) = self.tokens.clone() {
            return Some(Attached { host_toml, tokens });
        }
        let tokens = AttachedTokens::new(&host_toml, self.keys.clone(), labels());
        Some(Attached {
            host_toml,
            tokens: Arc::new(tokens),
        })
    }
}

/// flume's configuration folder, which holds the host's `host.toml` files:
/// `flume/` under `$XDG_CONFIG_HOME`, else under `~/.config`.
pub fn configuration_folder() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("flume")
}

/// The store's table of events: each event, by its sequence, with its name
/// and its arguments, which every read of the inbox takes in sequence.
pub static ACTS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("acts")
        .column(Column::integer("seq").primary_key())
        .column(Column::text("name"))
        .column(Column::json("args"))
});

/// The row of the event `e` at its place in the store's log: its
/// sequence, its name and its arguments, replacing the row it finds
/// there, so an event read again leaves one row. The row's name is the
/// one that `e`'s type carries, as weir's generator names it from the
/// pinned copy, so millpond spells no event's name
/// (a-reader-names-each-event-by-its-stores-generated-definition).
fn act<E: livestore_schema::Event>(
    e: &E,
    context: &MaterializeContext<'_>,
) -> Result<SqlStatement, MaterializeError> {
    let args = args(e)?;
    ACTS.query()
        .insert([
            ("seq", json!(context.event.seq_num.global)),
            ("name", json!(E::NAME)),
            ("args", args),
        ])
        .on_conflict(&["seq"], OnConflict::Replace)
        .as_sql()
        .map(SqlStatement::from)
        .map_err(|e| MaterializeError::Other(e.to_string()))
}

/// The store's table of the keys its inbox holds: one row for each key
/// whose capture the read lays, from the first write in the store's order
/// that lays it, with that write's sequence, host and time. Only a
/// `v1.CaptureTaken` whose key no row names, or a `v1.CapturesImported`
/// none of whose keys a row names, lays its records, as the read passes
/// over any other; such a write adds a row for each key whose
/// `capture.rec` its records hold (9, 10).
pub static HELD: LazyLock<Table> = LazyLock::new(|| {
    Table::new("held")
        .column(Column::text("key").primary_key())
        .column(Column::integer("seq"))
        .column(Column::text("host"))
        .column(Column::text("at"))
});

/// The store's table of offers: one row for each key, `<surface>/<delivery>`,
/// from the first `v1.CaptureOffered` of the key in the store's order,
/// with its sequence and the event's fields, each column named as the
/// event names its field (names-use-the-domains-terms). Only the row of
/// [`HELD`] of the key, before or after the offer, answers the row:
/// `taken_as` its key, `taken_by` the host and `taken_at` the time of the
/// write that holds the capture, each null while the inbox holds no
/// capture of the key, so the offer waits
/// (words-the-control-plane-takes-are-offered-to-the-inbox; 9, 10).
pub static OFFERS: LazyLock<Table> = LazyLock::new(|| {
    Table::new("offers")
        .column(Column::text("key").primary_key())
        .column(Column::integer("seq"))
        .column(Column::text("delivery"))
        .column(Column::text("member"))
        .column(Column::text("surface"))
        .column(Column::text("client").nullable())
        .column(Column::text("words"))
        .column(Column::boolean("new_intent"))
        .column(Column::text("at"))
        .column(Column::text("taken_as").nullable())
        .column(Column::text("taken_by").nullable())
        .column(Column::text("taken_at").nullable())
});

/// The event `e`'s arguments as the store holds them.
fn args<E: Serialize>(e: &E) -> Result<Value, MaterializeError> {
    serde_json::to_value(e).map_err(|e| MaterializeError::Other(e.to_string()))
}

/// The field `field` of `args` as text, empty where it holds none: the
/// store's check holds each event to its schema before it is committed.
fn field(args: &Value, field: &str) -> String {
    args[field].as_str().unwrap_or_default().to_string()
}

/// The key of each capture whose record, `inbox/captures/<key>/capture.rec`,
/// the records of `args` hold, as weir reads the record's place.
fn captures(args: &Value) -> Vec<String> {
    args["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["place"].as_str())
        .filter_map(|place| match Place::of(place) {
            Some(Ok(Place::Capture(key))) => Some(key.to_string()),
            _ => None,
        })
        .collect()
}

/// The rows by which the write `args` at `seq`, a take or an import whose
/// keys are `keys`, holds its captures: a row of `held` for each key whose
/// `capture.rec` its records hold, unless a row of `held` names any of
/// `keys` already, as the read then passes the write over and lays none
/// of its records; and the answer of each row of `offers` that one of
/// those rows names and that no capture answers yet. The insert's
/// `SELECT` reads `held` whole before it writes a row, so an import of
/// two keys holds both.
fn holds(seq: i64, args: &Value, keys: &[String]) -> Vec<SqlStatement> {
    let held = SqlStatement::new(
        r#"INSERT INTO "held" ("key", "seq", "host", "at")
SELECT "value", ?, ?, ? FROM json_each(?)
WHERE NOT EXISTS (SELECT 1 FROM "held" WHERE "key" IN (SELECT "value" FROM json_each(?)))
ON CONFLICT ("key") DO NOTHING"#,
        [
            SqlValue::Integer(seq),
            field(args, "host").into(),
            field(args, "at").into(),
            json!(captures(args)).to_string().into(),
            json!(keys).to_string().into(),
        ],
    );
    let answered = SqlStatement::new(
        r#"UPDATE "offers" SET "taken_as" = "held"."key", "taken_by" = "held"."host", "taken_at" = "held"."at"
FROM "held" WHERE "held"."key" = "offers"."key" AND "held"."seq" = ? AND "offers"."taken_as" IS NULL"#,
        [SqlValue::Integer(seq)],
    );
    vec![held, answered]
}

/// The rows of the offer `e` at its place in the store's log: its row of
/// `acts`; its row of `offers`, which a row of its key already there
/// keeps, so the first offer of a key keeps the row; and the answer of
/// that row by the row of `held` of its key, where the inbox already holds
/// a capture of it, so a take or an import before the offer answers it.
fn offered(
    e: &v1::CaptureOffered,
    context: &MaterializeContext<'_>,
) -> Result<Vec<SqlStatement>, MaterializeError> {
    let seq = context.event.seq_num.global;
    let args = args(e)?;
    let key = format!("{}/{}", field(&args, "surface"), field(&args, "delivery"));
    let row = OFFERS
        .query()
        .insert([
            ("key", json!(key)),
            ("seq", json!(seq)),
            ("delivery", args["delivery"].clone()),
            ("member", args["member"].clone()),
            ("surface", args["surface"].clone()),
            ("client", args["client"].clone()),
            ("words", args["words"].clone()),
            ("new_intent", args["new_intent"].clone()),
            ("at", args["at"].clone()),
        ])
        .on_conflict(&["key"], OnConflict::Ignore)
        .as_sql()
        .map(SqlStatement::from)
        .map_err(|e| MaterializeError::Other(e.to_string()))?;
    let answered = SqlStatement::new(
        r#"UPDATE "offers" SET "taken_as" = "held"."key", "taken_by" = "held"."host", "taken_at" = "held"."at"
FROM "held" WHERE "held"."key" = "offers"."key" AND "offers"."key" = ? AND "offers"."taken_as" IS NULL"#,
        [key.into()],
    );
    Ok(vec![act(e, context)?, row, answered])
}

/// The rows of the take `e` at its place in the store's log: its row of
/// `acts`, and, unless the inbox holds its key already, its row of `held`
/// and the answer of the offer of its key, so the first take of a key
/// answers the offer and a later take leaves it.
fn taken(
    e: &v1::CaptureTaken,
    context: &MaterializeContext<'_>,
) -> Result<Vec<SqlStatement>, MaterializeError> {
    let args = args(e)?;
    let mut rows = vec![act(e, context)?];
    let keys = [field(&args, "key")];
    rows.extend(holds(context.event.seq_num.global, &args, &keys));
    Ok(rows)
}

/// The rows of the import `e` at its place in the store's log: its row of
/// `acts`, and, unless the inbox holds any of its keys already, a row of
/// `held` for each capture it holds and the answer of the offer of each
/// of their keys.
fn imported(
    e: &v1::CapturesImported,
    context: &MaterializeContext<'_>,
) -> Result<Vec<SqlStatement>, MaterializeError> {
    let args = args(e)?;
    let mut rows = vec![act(e, context)?];
    let keys: Vec<String> = args["keys"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    rows.extend(holds(context.event.seq_num.global, &args, &keys));
    Ok(rows)
}

/// The store's LiveStore schema, not yet built: its three tables, `acts`,
/// each event by its sequence, `held`, each key whose capture the read
/// lays, and `offers`, each offer by its key with the write that holds
/// its capture; and the materializer of each event, which writes the
/// event's row of `acts` under the name its generated type carries, for
/// a take or an import its rows of `held`, and for an offer, a take or an
/// import the rows of `offers` they answer
/// (tables-are-livestores-wherever-they-are-read,
/// a-reader-names-each-event-by-its-stores-generated-definition). The tables stop
/// at an event of no name that this build knows, where LiveStore by itself
/// passes it over with a warning in no command's sight, so a store that an
/// earlier millpond wrote never reads as an empty inbox
/// (each-event-is-critical-unless-its-schema-marks-it-skippable). weir adds the
/// table that names the build at each opening, and builds it.
pub fn schema() -> SchemaBuilder {
    Schema::builder()
        .table(ACTS.clone())
        .table(HELD.clone())
        .table(OFFERS.clone())
        .materialize::<v1::BatchAnswered, _>(|e, c| act(&e, c))
        .materialize::<v1::BatchApplied, _>(|e, c| act(&e, c))
        .materialize::<v1::BatchPassed, _>(|e, c| act(&e, c))
        .materialize::<v1::BatchProposed, _>(|e, c| act(&e, c))
        .materialize::<v1::BatchWritten, _>(|e, c| act(&e, c))
        .materialize::<v1::CaptureOffered, _>(|e, c| offered(&e, c))
        .materialize::<v1::CaptureRead, _>(|e, c| act(&e, c))
        .materialize::<v1::CaptureTaken, _>(|e, c| taken(&e, c))
        .materialize::<v1::CapturesImported, _>(|e, c| imported(&e, c))
        .materialize::<v1::CursorMoved, _>(|e, c| act(&e, c))
        .materialize::<v1::SendLanded, _>(|e, c| act(&e, c))
        .materialize::<v1::SendRead, _>(|e, c| act(&e, c))
        .materialize::<v1::SettingsSet, _>(|e, c| act(&e, c))
        .materialize::<v1::TriggerReceived, _>(|e, c| act(&e, c))
        .materialize::<v1::WindowClosed, _>(|e, c| act(&e, c))
        .materialize::<v1::WindowHanded, _>(|e, c| act(&e, c))
        .materialize::<v1::WindowSent, _>(|e, c| act(&e, c))
        .unknown_event_handling(UnknownEventHandling::Fail)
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

/// The labels of each call that the host makes to the cloud.
pub(super) fn labels() -> CallLabels {
    CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
        .expect("the host's calls' labels are labels")
}

/// What `millpond host` tells the cloud of its computer at each connect of
/// a store: its `name`. The other facts are of a host that takes work, and
/// millpond offers none: no signer, no platform, and nothing free.
fn named(name: &str) -> OpeningFacts {
    OpeningFacts {
        labels: labels(),
        facts: HostFacts {
            host: name.to_string(),
            signer: None,
            signer_key_fingerprint: None,
            platforms: Vec::new(),
            free_cpu_cores: 0.0,
            free_memory_bytes: 0,
            is_draining: false,
            unpushable_repositories: Vec::new(),
        },
    }
}

/// Opens the drive's store, `stores/millpond_<drive>/` of `state`, through
/// weir-resident on the current runtime, speaking `spoken` with
/// [`schema`] and [`build`], attached through `attached` where a
/// `host.toml` names the drive, and with no backend otherwise. The
/// fields of [`WRITTEN`] may hold a path. Its end runs on `tasks`, when
/// `stop` is cancelled or the store is shut.
pub async fn open(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    spoken: Spoken,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    open_named(state, drive, attached, spoken, None, tasks, stop).await
}

/// Opens the drive's store as [`open`] does, its sync telling the cloud
/// that the host of `name` is connected, where one is given.
pub async fn open_named(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    spoken: Spoken,
    name: Option<&str>,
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
    opening.fields.identifiers = IDENTIFIERS;
    opening.fields.written = WRITTEN;
    opening.attached = attached;
    opening.facts = name.map(named);
    weir_resident::store::open(opening, tasks, stop).await
}

/// Where a command opens its drive's store: millpond's state folder,
/// flume's accounts, and the runtime that `main` builds, whose handle the
/// store's calls block on, so the rest of the crate stays synchronous.
#[derive(Clone)]
pub struct Stores {
    pub state: PathBuf,
    pub accounts: Accounts,
    /// The events every store opens speaking, against which weir checks
    /// each event before it commits it: [`spoken`] in every build of
    /// millpond, and others only where one of this crate's unit tests
    /// gives them.
    spoken: Spoken,
    /// How long a read from a store's source waits for its first pull:
    /// [`PULL_WAIT`] in every build of millpond, and less only where one of
    /// this crate's unit tests gives it.
    pull_wait: Duration,
    runtime: Handle,
    tasks: TaskTracker,
    stop: CancellationToken,
}

impl Stores {
    /// The stores of this host: millpond's state folder and flume's
    /// accounts as the environment places them, on `runtime`.
    pub fn new(runtime: Handle) -> Stores {
        let state = state_folder();
        let accounts = Accounts::at(&configuration_folder(), &state);
        Stores::at(&state, accounts, runtime)
    }

    /// The folder of the files that this host keeps of `drive`'s adapters and
    /// of its work.
    pub fn adapters(&self, drive: &DriveId) -> PathBuf {
        self.state.join("adapters").join(drive.as_str())
    }

    /// The stores of the state folder `state` and the accounts `accounts`,
    /// on `runtime`.
    pub fn at(state: &Path, accounts: Accounts, runtime: Handle) -> Stores {
        Stores {
            state: state.to_path_buf(),
            accounts,
            spoken: spoken(),
            pull_wait: PULL_WAIT,
            runtime,
            tasks: TaskTracker::new(),
            stop: CancellationToken::new(),
        }
    }

    /// The same stores, each opened speaking `spoken` in place of
    /// [`spoken`]. Only this crate's unit tests reach it, to commit events
    /// that [`SPEAKS`] does not name yet; no build of millpond has
    /// it.
    #[cfg(test)]
    pub(crate) fn speaking(mut self, spoken: Spoken) -> Stores {
        self.spoken = spoken;
        self
    }

    /// The same stores, whose reads from their source wait `pull_wait` in
    /// place of [`PULL_WAIT`]. Only this crate's unit tests reach it.
    #[cfg(test)]
    pub(crate) fn waiting(mut self, pull_wait: Duration) -> Stores {
        self.pull_wait = pull_wait;
        self
    }

    /// How long a read from a store's source waits for its first pull.
    pub(crate) fn pull_wait(&self) -> Duration {
        self.pull_wait
    }

    /// The events each store opens speaking.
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

    /// Ends what a command may leave running once its stores are shut, the
    /// reads of the host's key: `main` calls it after every command and
    /// before it returns, since a process that ends first leaves the record
    /// of its read in `children/`
    /// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
    pub fn end(&self) -> Result<(), StillRunning> {
        self.block_on(self.accounts.end_reads())
    }
}

/// `why` the store in `folder` does not read, and where that is an event in a
/// form that this build does not read, what the person does, in one sentence.
/// millpond reads one form of each event
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format),
/// and moves no store by itself, since what it held is then in the copy alone.
pub(crate) fn told(why: String, folder: &Path) -> String {
    let Some(event) = unread(&why) else {
        return why;
    };
    format!(
        "the store at {} holds `{event}` in a form that this millpond does not read: where an \
         earlier millpond wrote it, start over with an empty inbox by moving that folder to \
         another place, which keeps it as your copy, or, where the cloud keeps the drive, by \
         making a new drive; where a newer one wrote it, update millpond",
        folder.display()
    )
}

/// The event that LiveStore's failure `why` names as one it does not know, or
/// as one of another form than its type. LiveStore gives the failure as text
/// alone.
fn unread(why: &str) -> Option<&str> {
    let unknown = why
        .split_once("unknown event ")
        .and_then(|(_, named)| named.split_once(" (EventDefinitionMissing)"));
    let other_form = why
        .split_once("invalid args for ")
        .and_then(|(_, named)| named.split_once(": "));
    unknown.or(other_form).map(|(event, _)| event)
}

/// Each row that `sql` reads of the store's tables now, or why they do not
/// read, naming the store.
fn rows(store: &OpenStore, sql: &str) -> Result<Vec<Map<String, Value>>, String> {
    let tables = store.tables().ok_or_else(|| match store.closed() {
        Some(closed) => told(closed.to_string(), store.folder()),
        None => format!("the store {} is shut", store.id()),
    })?;
    tables
        .rows(sql, &[])
        .map_err(|error| format!("the store {} could not be read: {error}", store.id()))
}

/// Each row of `acts`, in sequence, as the store's tables hold it now: the
/// event's sequence, its name and its arguments.
pub fn acts(store: &OpenStore) -> Result<Vec<(u64, String, Value)>, String> {
    rows(store, "select seq, name, args from acts order by seq")?
        .into_iter()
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

/// Each row of `offers`, in the order of its sequence, as the store's
/// tables hold it now: the offer of each key, with the take that answered
/// it.
pub fn offers(store: &OpenStore) -> Result<Vec<Offered>, String> {
    let sql = "select seq, key, delivery, member, surface, client, words, new_intent, at, \
               taken_as, taken_by, taken_at from offers order by seq";
    rows(store, sql)?
        .into_iter()
        .map(|row| {
            let row = Value::Object(row);
            let seq = row["seq"]
                .as_u64()
                .ok_or_else(|| format!("the store {} holds an offer of no sequence", store.id()))?;
            let optional = |column: &str| row[column].as_str().map(str::to_string);
            Ok(Offered {
                seq,
                key: field(&row, "key"),
                delivery: field(&row, "delivery"),
                member: field(&row, "member"),
                surface: field(&row, "surface"),
                client: optional("client"),
                words: field(&row, "words"),
                new_intent: row["new_intent"]
                    .as_bool()
                    .or_else(|| row["new_intent"].as_i64().map(|bit| bit != 0))
                    .unwrap_or_default(),
                at: field(&row, "at"),
                taken_as: optional("taken_as"),
                taken_by: optional("taken_by"),
                taken_at: optional("taken_at"),
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io;
    use std::process::{Command, Stdio};
    use std::time::Instant;

    use livestore_schema::EventInput;
    use weir_attach::{StoreEnd, StoreRun, HOST_TOML};
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::sync::Backend;

    use super::*;
    use crate::events::Event;
    use crate::store::drive::{local, LOCAL};
    use crate::store::fixture::{capture_line, mcp_offer, palette_offer, Host, KEY, MCP, PALETTE};
    use crate::store::SPEAKS_EVERY_EVENT;

    /// The drive's store of the kit's state folder, speaking every event of
    /// the schema, so a test commits any of them.
    pub(crate) async fn opened(
        kit: &Kit,
        drive: &DriveId,
        attached: Option<Attached>,
    ) -> OpenStore {
        open(
            kit.state(),
            drive,
            attached,
            SPEAKS_EVERY_EVENT,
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
        let unnamed: Vec<(&str, Option<&str>)> = drives.iter().map(|id| (*id, None)).collect();
        attach_named(accounts, account, &unnamed, stores);
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host to the cloud at an origin that refuses every connection for
    /// `drives`, each an id with its name where it has one, and each
    /// listing the stores `stores`.
    pub(crate) fn attach_named(
        accounts: &Path,
        account: &str,
        drives: &[(&str, Option<&str>)],
        stores: &[&str],
    ) {
        attach_at("http://127.0.0.1:9", accounts, account, drives, stores);
    }

    /// Writes the account's `host.toml` as [`attach_named`] does, attaching
    /// the host to the cloud at `origin`.
    pub(crate) fn attach_at(
        origin: &str,
        accounts: &Path,
        account: &str,
        drives: &[(&str, Option<&str>)],
        stores: &[&str],
    ) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address(origin).unwrap(),
            drives: drives
                .iter()
                .map(|(id, name)| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: name.map(str::to_string),
                    stores: stores.iter().map(|store| (*store).to_string()).collect(),
                })
                .collect(),
            tools: Default::default(),
        };
        weir_attach::write_attachment(&folder.join(HOST_TOML), &attachment).unwrap();
    }

    /// Writes the host's own `host.toml` in the configuration folder
    /// `configuration`, holding `drives` after its format.
    pub(crate) fn own(configuration: &Path, drives: &str) {
        std::fs::create_dir_all(configuration).unwrap();
        let text = format!("format = \"{}\"\n\n{drives}", weir_attach::OWN_FORMAT);
        std::fs::write(configuration.join(HOST_TOML), text).unwrap();
    }

    /// A child call that runs the program `credentials` beside the state
    /// folder in place of the credential store's own, so no test reads a
    /// key of its host.
    struct StandIn(Children);

    impl Runs for StandIn {
        fn run<'a>(
            &'a self,
            run: StoreRun,
            halt: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = io::Result<StoreEnd>> + Send + 'a>> {
            let state = self.0.folder().parent().unwrap();
            let run = StoreRun {
                program: state.with_file_name("credentials"),
                args: Vec::new(),
                ..run
            };
            self.0.run(run, halt)
        }
    }

    /// A command's stores on a scratch folder, where the store of the drive
    /// `family` is attached and the credential store's program is a
    /// stand-in that runs `first`, starts a child of its own, writes both
    /// pids to `pids` and hangs.
    struct HungRead {
        dir: tempfile::TempDir,
        stores: Stores,
        _runtime: tokio::runtime::Runtime,
    }

    impl HungRead {
        fn new(first: &str) -> HungRead {
            use std::os::unix::fs::PermissionsExt;

            let dir = tempfile::tempdir().unwrap();
            let (state, config) = (dir.path().join("state"), dir.path().join("config"));
            attach(&config.join(ACCOUNTS), "acme", &["family"]);
            let program = dir.path().join("credentials");
            let pids = dir.path().join("pids");
            std::fs::write(
                &program,
                format!(
                    "#!/bin/sh\n{first}\nsleep 300 &\necho $$ $! > '{0}.new'\nmv '{0}.new' '{0}'\nwait\n",
                    pids.display()
                ),
            )
            .unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap();
            let accounts =
                Accounts::reading(&config, &state, |children| Arc::new(StandIn(children)));
            let stores = Stores::at(&state, accounts, runtime.handle().clone());
            HungRead {
                dir,
                stores,
                _runtime: runtime,
            }
        }

        /// The names of the records in `children/`, none where no read
        /// made the folder.
        fn records(&self) -> Vec<String> {
            std::fs::read_dir(self.stores.state.join("children"))
                .into_iter()
                .flatten()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect()
        }

        /// The pids of the stand-in and of its child, once it hangs.
        async fn hangs(&self) -> Vec<String> {
            let until = Instant::now() + Duration::from_secs(9);
            loop {
                if let Ok(pids) = std::fs::read_to_string(self.dir.path().join("pids")) {
                    return pids.split_whitespace().map(str::to_string).collect();
                }
                assert!(Instant::now() < until, "no read of the key began");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    }

    /// Whether the process `pid` runs.
    fn runs(pid: &str) -> bool {
        Command::new("/bin/kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    }

    /// A command that wrote to a store that syncs, whose read of the host's
    /// key hangs through a stand-in that begins with `first`, leaves no
    /// record in `children/` and no process at its end.
    fn a_hung_read_is_gone_at_the_end(first: &str) {
        let hung = HungRead::new(first);
        let family = DriveId::new("family").unwrap();
        let pids = hung.stores.block_on(async {
            let tasks = Tasks::new();
            let store = hung.stores.lead(&family, None, &tasks).await.unwrap();
            store.commit(vec![example("v1.SettingsSet")]).await.unwrap();
            let pids = hung.hangs().await;
            assert_eq!(hung.records(), [pids[0].clone()]);
            store.shut().await.unwrap();
            pids
        });
        assert_eq!(hung.stores.end(), Ok(()));
        assert_eq!(hung.records(), Vec::<String>::new());
        assert_eq!(pids.len(), 2, "{pids:?}");
        // The host's first process reaps the stand-in's own child, a moment
        // after its group is killed.
        let until = Instant::now() + Duration::from_secs(5);
        while pids.iter().any(|pid| runs(pid)) {
            assert!(Instant::now() < until, "one of {pids:?} still runs");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The stand-in ends half a second after `SIGTERM`, so a command that
    /// does not wait for it returns first.
    #[test]
    fn a_hung_read_that_takes_sigterm_is_gone_at_the_commands_end() {
        a_hung_read_is_gone_at_the_end("trap 'sleep 0.5; exit 0' TERM");
    }

    #[test]
    fn a_hung_read_that_ignores_sigterm_is_gone_at_the_commands_end() {
        a_hung_read_is_gone_at_the_end("trap '' TERM");
    }

    /// A command whose store has no backend reads no key, so its end finds
    /// nothing to wait for.
    #[test]
    fn a_command_that_read_no_key_ends_with_nothing_to_wait_for() {
        let hung = HungRead::new("");
        hung.stores.read(&local()).unwrap();
        assert!(hung.stores.accounts.reads.tracker().is_empty());
        assert_eq!(hung.stores.end(), Ok(()));
        assert!(!hung.stores.state.join("children").exists());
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
            let settings = example("v1.SettingsSet");
            let written = settings.args().clone();
            store.commit(vec![settings]).await.unwrap();
            assert_eq!(acts(&store).unwrap().len(), 1);
            store.shut().await.unwrap();
            drop(store);

            let again = opened(&kit, &local(), None).await;
            let kept = acts(&again).unwrap();
            assert_eq!(kept.len(), 1, "{kept:?}");
            let (seq, name, args) = &kept[0];
            assert_eq!(*seq, 1);
            assert_eq!(name, "v1.SettingsSet");
            assert_eq!(args, &written);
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

    /// Commits each of `events` to `store` in the order given, one commit
    /// each.
    async fn commit_each(store: &OpenStore, events: &[&(String, Value)]) {
        for (name, args) in events {
            let input = Event::read(name, args.clone()).unwrap().input().unwrap();
            store.commit(vec![input]).await.unwrap();
        }
    }

    /// The take of `key`, of the source `source`, by `host` at `at`.
    fn take_of(host: &'static str, key: &str, source: &str, at: &str) -> (String, Value) {
        Host::new(host).take_line(&capture_line(key, source), None, at)
    }

    /// The take that answers `offer`, as (taken_as, taken_by, taken_at).
    fn answer(offer: &Offered) -> (Option<&str>, Option<&str>, Option<&str>) {
        (
            offer.taken_as.as_deref(),
            offer.taken_by.as_deref(),
            offer.taken_at.as_deref(),
        )
    }

    /// `mcp`'s offer, marked, and no other event is one row of `offers`
    /// under its key, of the sequence 1, with each of the offer's fields
    /// and no take (drive-store, "An offer's row").
    #[test]
    fn an_offer_is_a_row_of_offers() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            commit_each(&store, &[&mcp_offer()]).await;
            assert_eq!(
                offers(&store).unwrap(),
                [Offered {
                    seq: 1,
                    key: MCP.into(),
                    delivery: "dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13".into(),
                    member: "member-7f3a".into(),
                    surface: "mcp".into(),
                    client: Some("Claude Code".into()),
                    words: "Globex wants orders exported as CSV".into(),
                    new_intent: true,
                    at: "2026-12-15T09:05:00Z".into(),
                    taken_as: None,
                    taken_by: None,
                    taken_at: None,
                }]
            );
        });
    }

    /// Two offers of one delivery whose words differ are one row, the
    /// first's, with its sequence and its words (drive-store, "Two offers
    /// of one delivery"; 9, 10).
    #[test]
    fn two_offers_of_one_delivery_are_one_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let first = palette_offer();
            let mut second = palette_offer();
            second.1["words"] = json!("Globex asked whether exports can run hourly");
            commit_each(&store, &[&first, &second]).await;
            let rows = offers(&store).unwrap();
            let [row] = rows.as_slice() else {
                panic!("one row: {rows:?}");
            };
            assert_eq!(row.key, PALETTE);
            assert_eq!(row.seq, 1);
            assert_eq!(row.words, "Globex asked whether exports can run nightly");
            assert!(!row.new_intent);
            assert_eq!(row.client, None);
            assert_eq!(answer(row), (None, None, None));
        });
    }

    /// The offer of `mcp`, then deneb's take of its key at 09:10, answers
    /// its row: `taken_as` the key, `taken_by` deneb and `taken_at` the
    /// take's time (drive-store, "A take answers the row").
    #[test]
    fn the_first_take_of_its_key_answers_the_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let take = take_of("deneb", MCP, "mcp", "2026-12-15T09:10:00Z");
            commit_each(&store, &[&mcp_offer(), &take]).await;
            let rows = offers(&store).unwrap();
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(
                answer(&rows[0]),
                (Some(MCP), Some("deneb"), Some("2026-12-15T09:10:00Z"))
            );
        });
    }

    /// A take of the key by vega after deneb's leaves the row naming
    /// deneb's take (drive-store, "A take on each of two hosts").
    #[test]
    fn a_later_take_leaves_the_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let first = take_of("deneb", MCP, "mcp", "2026-12-15T09:10:00Z");
            let second = take_of("vega", MCP, "mcp", "2026-12-15T09:11:00Z");
            commit_each(&store, &[&mcp_offer(), &first, &second]).await;
            let rows = offers(&store).unwrap();
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(
                answer(&rows[0]),
                (Some(MCP), Some("deneb"), Some("2026-12-15T09:10:00Z"))
            );
        });
    }

    /// deneb's take of the palette's key, then the palette's offer of that
    /// delivery: the offer's row names deneb's take (drive-store, "A take
    /// before its offer").
    #[test]
    fn a_take_before_its_offer_answers_the_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let take = take_of("deneb", PALETTE, "palette", "2026-12-15T08:59:00Z");
            commit_each(&store, &[&take, &palette_offer()]).await;
            let rows = offers(&store).unwrap();
            let [row] = rows.as_slice() else {
                panic!("one row: {rows:?}");
            };
            assert_eq!(row.seq, 2);
            assert_eq!(
                answer(row),
                (Some(PALETTE), Some("deneb"), Some("2026-12-15T08:59:00Z"))
            );
        });
    }

    /// Each row of `held`, in the order of its sequence and then of its
    /// key, as (key, seq, host, at).
    fn held(store: &OpenStore) -> Vec<(String, u64, String, String)> {
        rows(
            store,
            "select key, seq, host, at from held order by seq, key",
        )
        .unwrap()
        .into_iter()
        .map(|row| {
            let text = |column: &str| row[column].as_str().unwrap().to_string();
            (
                text("key"),
                row["seq"].as_u64().unwrap(),
                text("host"),
                text("at"),
            )
        })
        .collect()
    }

    /// The row of `held` of `key`, by `host` at `at`, of the sequence
    /// `seq`.
    fn row(key: &str, seq: u64, host: &str, at: &str) -> (String, u64, String, String) {
        (key.into(), seq, host.into(), at.into())
    }

    /// deneb's take of sluice 0.97.0, then vega's, hold one row of `held`,
    /// deneb's (drive-store, "A take on each of two hosts holds one row").
    #[test]
    fn a_take_on_each_of_two_hosts_holds_one_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let first = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let second = Host::new("vega").take("sluice", "0.97.0", None, "2026-11-19T10:04:00Z");
            commit_each(&store, &[&first, &second]).await;
            assert_eq!(held(&store), [row(KEY, 1, "deneb", "2026-11-19T10:03:00Z")]);
        });
    }

    /// deneb's import of sluice 0.97.0 and the palette's key in one write
    /// holds a row of each key, of that write (drive-store, "An import of
    /// two keys holds both").
    #[test]
    fn an_import_of_two_keys_holds_both() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let at = "2026-12-15T09:10:00Z";
            let import = Host::new("deneb").import_keys(&[KEY, PALETTE], at);
            commit_each(&store, &[&import]).await;
            assert_eq!(
                held(&store),
                [row(PALETTE, 1, "deneb", at), row(KEY, 1, "deneb", at)]
            );
        });
    }

    /// vega's import of sluice 0.97.0 and the palette's key, after deneb's
    /// take of sluice 0.97.0, is passed over by the read and holds neither
    /// key (drive-store, "An import that the read passes over holds none of
    /// its keys").
    #[test]
    fn a_passed_over_import_holds_none_of_its_keys() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let take = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let import = Host::new("vega").import_keys(&[KEY, PALETTE], "2026-12-15T09:10:00Z");
            commit_each(&store, &[&take, &import]).await;
            assert_eq!(held(&store), [row(KEY, 1, "deneb", "2026-11-19T10:03:00Z")]);
        });
    }

    /// The palette's offer, then deneb's import of its key at 09:10: the
    /// row names deneb's import (drive-store, "An import answers the row").
    #[test]
    fn an_import_answers_the_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let import = Host::new("deneb").import(PALETTE, "2026-12-15T09:10:00Z");
            commit_each(&store, &[&palette_offer(), &import]).await;
            let rows = offers(&store).unwrap();
            let [row] = rows.as_slice() else {
                panic!("one row: {rows:?}");
            };
            assert_eq!(
                answer(row),
                (Some(PALETTE), Some("deneb"), Some("2026-12-15T09:10:00Z"))
            );
        });
    }

    /// deneb's import of the palette's key, then the palette's offer: the
    /// offer's row names deneb's import (drive-store, "An import before its
    /// offer").
    #[test]
    fn an_import_before_its_offer_answers_the_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let import = Host::new("deneb").import(PALETTE, "2026-12-15T08:59:00Z");
            commit_each(&store, &[&import, &palette_offer()]).await;
            let rows = offers(&store).unwrap();
            let [row] = rows.as_slice() else {
                panic!("one row: {rows:?}");
            };
            assert_eq!(row.seq, 2);
            assert_eq!(
                answer(row),
                (Some(PALETTE), Some("deneb"), Some("2026-12-15T08:59:00Z"))
            );
        });
    }

    /// deneb's take of sluice 0.97.0, the palette's offer, then vega's
    /// import of sluice 0.97.0 and the palette's key, which the read passes
    /// over: the offer's row names no capture (drive-store, "An import that
    /// the read passes over answers no row").
    #[test]
    fn a_passed_over_import_answers_no_row() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit, &local(), None).await;
            let take = Host::new("deneb").take("sluice", "0.97.0", None, "2026-11-19T10:03:00Z");
            let import = Host::new("vega").import_keys(&[KEY, PALETTE], "2026-12-15T09:10:00Z");
            commit_each(&store, &[&take, &palette_offer(), &import]).await;
            let rows = offers(&store).unwrap();
            let [row] = rows.as_slice() else {
                panic!("one row: {rows:?}");
            };
            assert_eq!(answer(row), (None, None, None));
        });
    }

    /// A store opened as every build of millpond opens it speaks the
    /// events [`SPEAKS`] names alone: a commit of the settings and a
    /// `v1.SendRead` is refused naming the store and the event, and the
    /// store holds neither
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks).
    #[test]
    fn a_commit_of_an_unspoken_event_commits_nothing() {
        assert_eq!(spoken().names, SPEAKS);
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
                .commit(vec![example("v1.SettingsSet"), example("v1.SendRead")])
                .await
                .expect_err("an unspoken event was committed")
                .to_string();
            assert!(refused.contains("millpond_local"), "{refused}");
            assert!(refused.contains("v1.SendRead"), "{refused}");
            assert!(
                refused.contains("none of the event names that the cloud speaks"),
                "{refused}"
            );
            assert!(acts(&store).unwrap().is_empty());
        });
    }

    #[test]
    fn the_drive_local_has_no_backend_whatever_an_account_names() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("config"), kit.state());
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
            let accounts = Accounts::at(&kit.state().join("config"), kit.state());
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
            let accounts = Accounts::at(&kit.state().join("config"), kit.state());
            attach_listing(accounts.folder(), "acc-a", &["d1"], &["flume", "sluice"]);
            let d1 = DriveId::new("d1").unwrap();
            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    /// flume writes each drive's `stores`, and a file from before it wrote
    /// them gives none: both read, and each names its drive. The store of
    /// the drive that lists none opens, takes a write and reads it back,
    /// with no backend
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    #[test]
    fn a_host_toml_is_read_whether_or_not_its_drive_holds_stores() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("config"), kit.state());
            for (account, drive) in [
                ("acc-a", "id = \"d1\"\nstores = [\"flume\", \"millpond\"]\n"),
                ("acc-b", "id = \"d2\"\n"),
            ] {
                let folder = accounts.folder().join(account);
                std::fs::create_dir_all(&folder).unwrap();
                let text = format!(
                    "format = \"weir-attachment/1\"\n\
                     host_id = \"hst-21fe31dfa154a261626bf854046fd227\"\n\
                     account_id = \"{account}\"\n\
                     cloud_origin = \"http://127.0.0.1:9\"\n\n\
                     [[drives]]\n{drive}"
                );
                std::fs::write(folder.join(HOST_TOML), text).unwrap();
            }
            for (drive, account) in [("d1", "acc-a"), ("d2", "acc-b")] {
                assert_eq!(
                    accounts.naming(&DriveId::new(drive).unwrap()),
                    Some(accounts.folder().join(account).join(HOST_TOML))
                );
            }

            let d2 = DriveId::new("d2").unwrap();
            let store = opened(&kit, &d2, accounts.attached(&d2)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
            store.commit(vec![example("v1.SettingsSet")]).await.unwrap();
            assert_eq!(acts(&store).unwrap().len(), 1);
        });
    }

    /// A store that syncs takes a path of the computer in the words that
    /// somebody wrote: settings whose rule names its repository by a folder,
    /// a send there, and a record with a member's words. A path in another
    /// field is refused, naming the field, and so is a secret in written words.
    #[test]
    fn a_store_that_syncs_takes_a_path_in_written_words_alone() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("config"), kit.state());
            attach(accounts.folder(), "acc-a", &["d1"]);
            let d1 = DriveId::new("d1").unwrap();
            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert!(matches!(store.backend(), Backend::Cloud { .. }));
            let with = |name: &str, field: &str, text: &str| {
                let mut args = example(name).args().clone();
                args[field] = json!(text);
                Event::read(name, args).unwrap().input().unwrap()
            };
            let settings = "[[rules]]\nrepository = \"~/Code/boomdrive\"\n";
            let target = "place:update:family--1:/Users/dana/Code/boomdrive";
            let mut take = example("v1.CaptureTaken").args().clone();
            take["records"][0]["text"] = json!("excerpt: See ~/notes/shop.md\n");
            for event in [
                with("v1.SettingsSet", "text", settings),
                with("v1.WindowSent", "target", target),
                Event::read("v1.CaptureTaken", take)
                    .unwrap()
                    .input()
                    .unwrap(),
            ] {
                store.commit(vec![event]).await.unwrap();
            }
            let secret = ["ghp", "_", "a1B2c3D4e5F6a7B8c9D0e1F2a3B4c5D6e7F8"].concat();
            for (event, field) in [
                (with("v1.SettingsSet", "host", "~/altair"), "/host"),
                (with("v1.SettingsSet", "text", &secret), "/text"),
            ] {
                let why = store.commit(vec![event]).await.unwrap_err().to_string();
                assert!(why.contains(field), "{why}");
            }
            assert_eq!(acts(&store).unwrap().len(), 3);
        });
    }

    #[test]
    fn a_drive_no_account_names_has_no_backend() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = Accounts::at(&kit.state().join("config"), kit.state());
            attach(accounts.folder(), "acc-a", &["d1"]);
            let d4 = DriveId::new("d4").unwrap();
            assert_eq!(accounts.naming(&d4), None);
            let store = opened(&kit, &d4, accounts.attached(&d4)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    /// A drive of the host's own `host.toml` is no account's, so its store
    /// has no backend (a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
    #[test]
    fn a_drive_of_the_hosts_own_file_has_no_backend() {
        kit::run(Setup::default(), |kit| async move {
            let configuration = kit.state().join("config");
            let accounts = Accounts::at(&configuration, kit.state());
            attach(accounts.folder(), "acc-a", &["d1"]);
            own(&configuration, "[[drives]]\nid = \"d2\"\n");
            let d2 = DriveId::new("d2").unwrap();
            let listed = accounts.drives().unwrap();
            assert!(listed.unread.is_empty(), "{:?}", listed.unread);
            assert!(listed.drives.iter().any(|kept| kept.id == "d2"));
            assert_eq!(accounts.naming(&d2), None);
            let store = opened(&kit, &d2, accounts.attached(&d2)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }
}
