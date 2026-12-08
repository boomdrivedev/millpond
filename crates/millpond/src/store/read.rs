//! The inbox read from the drive's store: each event's records laid in the
//! store's order, and the whole read by weir's read
//! (millponds-inbox-is-weirs-records-laid-in-its-stores-order).

use std::collections::BTreeMap;

use serde_json::Value;
use weir_resident::store::OpenStore;
use weir_signals::{InboxAt, Place};

use super::open::acts;

/// The newest settings the store records: their text whole, the host that
/// recorded them and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub text: String,
    pub host: String,
    pub at: String,
}

/// The inbox at the head of the host's copy of the store, and the settings
/// recorded there.
#[derive(Clone, Debug)]
pub struct Read {
    pub inbox: InboxAt,
    pub settings: Option<Recorded>,
}

/// Whether weir appends to the file at `place`: `moves.rec`, a batch's file
/// and `sends.rec`, whose records never change once written.
pub fn appends(place: &Place) -> bool {
    matches!(place, Place::Moves | Place::Batch(_) | Place::Sends(_))
}

/// The inbox and the settings that `acts`, each event's sequence, name and
/// arguments in the store's order, lay: each event's records laid by their
/// place, after the place's text where weir appends there and in place of
/// it elsewhere, then read whole by weir's read; where weir refuses what
/// was laid, the read refuses naming the place and why.
pub fn lay(acts: &[(u64, String, Value)]) -> Result<Read, String> {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut settings = None;
    for (_, name, args) in acts {
        if name == "v1.SettingsSet" {
            settings = Some(Recorded {
                text: text(args, "text"),
                host: text(args, "host"),
                at: text(args, "at"),
            });
            continue;
        }
        for record in args["records"].as_array().into_iter().flatten() {
            let place = text(record, "place");
            let records = text(record, "text");
            let append = matches!(Place::of(&place), Some(Ok(at)) if appends(&at));
            if append {
                files.entry(place).or_default().push_str(&records);
            } else {
                files.insert(place, records);
            }
        }
    }
    let inbox = InboxAt::read(&files)
        .map_err(|error| format!("the inbox laid from the store is refused: {error}"))?;
    Ok(Read { inbox, settings })
}

/// The field `field` of `value` as text, empty where it holds none: the
/// store's check holds each event to its schema before it is committed.
fn text(value: &Value, field: &str) -> String {
    value[field].as_str().unwrap_or_default().to_string()
}

/// The inbox and the settings at the head of the host's copy of `store`.
pub fn read(store: &OpenStore) -> Result<Read, String> {
    lay(&acts(store)?)
}
