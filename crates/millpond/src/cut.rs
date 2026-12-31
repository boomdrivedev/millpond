//! The batch that a curation run sorts, `millpond signals --unmoved
//! --take`: the one place where a run's reading parts from a plain look
//! ([`crate::curation::signals`]), which takes nothing and waits for
//! nothing.
//!
//! The reading first takes each offer of a member's words that waits, in
//! the turn of a tick, or waits while a tick of this computer takes them,
//! for [`WITHIN`] at the most. It then cuts the batch once, from one read,
//! and names each offer that it could not take, with why
//! (each-wait-names-whom-or-what-it-waits-on). A capture from after the
//! press that asked for the run is left for the next sort, and is named so.

use std::collections::{BTreeMap, BTreeSet};
use std::thread;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use serde_json::{json, Value};

use crate::curation::{self, Unmoved};
use crate::offers;
use crate::secret;
use crate::state;
use crate::store::kept::Kept;
use crate::store::read::{Offered, Read};
use crate::take::Taker;

/// How long a run's reading waits at the most before it cuts its batch. A
/// write that has begun by then still ends.
pub const WITHIN: Duration = Duration::from_secs(60);

/// How long it waits between its looks while a tick has the turn.
const AGAIN: Duration = Duration::from_millis(500);

/// What stands in an answer for words that hold a secret
/// (no-tool-repeats-a-secret-or-a-private-name).
const UNSHOWN: &str = "(words that hold a secret, not shown)";

/// The most characters of a member's words that a sentence quotes.
const QUOTED: usize = 80;

/// The batch of a run in the drive `kept`, whose inbox `taker` reaches:
/// the signals that nobody has moved, once the offers that wait are taken,
/// within `within`. Where `pressed` is given, each capture from after it is
/// named in `next` and is not in `signals`.
pub fn cut(
    taker: &Taker,
    kept: &Kept,
    pressed: Option<Timestamp>,
    within: Duration,
) -> Result<Value, String> {
    let until = Instant::now() + within;
    // A drive with no store here and no cloud has nothing to take, and no
    // store is made for it.
    if !kept.stored && taker.stores.accounts.attached(&kept.drive).is_none() {
        let read = taker.stores.read_kept(kept)?;
        return Ok(answer(
            taker,
            &read,
            pressed,
            within,
            None,
            &BTreeMap::new(),
        ));
    }
    let behind = caught_up(taker, within)?;
    let mut refused = BTreeMap::new();
    let read = loop {
        let read = taker.stores.read(&kept.drive)?;
        let done = !read
            .waiting()
            .iter()
            .any(|offer| !is_after(&offer.at, pressed) && !refused.contains_key(&offer.key));
        // An offer on a copy that is behind may be taken elsewhere already.
        if done || behind.is_some() || Instant::now() >= until {
            break read;
        }
        match state::try_turn(&taker.inbox.state)? {
            Some(_turn) => refused.extend(offers::take_waiting(taker, Some(until))?.refused),
            None => {
                thread::sleep(AGAIN.min(until.saturating_duration_since(Instant::now())));
            }
        }
    };
    Ok(answer(taker, &read, pressed, within, behind, &refused))
}

/// Waits at most `within` for the host's copy to hold what the cloud holds,
/// and gives why it does not, where it does not. A drive with no cloud waits
/// for nothing.
fn caught_up(taker: &Taker, within: Duration) -> Result<Option<String>, String> {
    let held = taker.stores.hold(&taker.inbox.drive)?;
    let caught = held.caught_up(taker.stores.pull_wait().min(within));
    held.shut();
    Ok(caught.err())
}

/// Whether the time `at` is after the press, as instants. One that does not
/// read is not.
fn is_after(at: &str, pressed: Option<Timestamp>) -> bool {
    match (at.parse::<Timestamp>(), pressed) {
        (Ok(at), Some(pressed)) => at > pressed,
        _ => false,
    }
}

/// The answer, cut from `read` alone.
fn answer(
    taker: &Taker,
    read: &Read,
    pressed: Option<Timestamp>,
    within: Duration,
    behind: Option<String>,
    refused: &BTreeMap<String, String>,
) -> Value {
    let (after, batch): (Vec<Unmoved>, Vec<Unmoved>) = curation::unmoved(&read.inbox)
        .into_iter()
        .partition(|unmoved| is_after(&unmoved.event_at, pressed));
    let (later, left): (Vec<&Offered>, Vec<&Offered>) = read
        .waiting()
        .into_iter()
        .partition(|offer| is_after(&offer.at, pressed));
    let machine = taker.machine;
    let untaken: Vec<Value> = left
        .into_iter()
        .map(|offer| {
            let quoted = quote(&offer.words);
            let (state, why) = if let Some(why) = refused.get(&offer.key) {
                let why = format!(
                    "{quoted} is not in this sort: the computer {machine} refused it: {why}. Each \
                     tick tries it again"
                );
                ("refused", why)
            } else {
                let cause = match &behind {
                    Some(_) => "does not hold yet what the cloud holds".to_string(),
                    None => format!("did not take it within {} seconds", within.as_secs()),
                };
                let why = format!(
                    "{quoted} is not in this sort: it still waits for the computer {machine}, \
                     which {cause}. The next tick there takes it"
                );
                ("waits", why)
            };
            json!({
                "key": offer.key,
                "at": offer.at,
                "asserted_by": offer.member,
                "words": secret::shown(&offer.words).unwrap_or(UNSHOWN),
                "computer": machine,
                "state": state,
                "why": why,
            })
        })
        .collect();
    let mut named = BTreeSet::new();
    let mut next: Vec<Value> = Vec::new();
    let taken = after.iter().map(|unmoved| {
        let (by, words) = (&unmoved.asserted_by, &unmoved.excerpt);
        (&unmoved.key, &unmoved.event_at, by, words)
    });
    let waiting = later
        .iter()
        .map(|offer| (&offer.key, &offer.at, &offer.member, &offer.words));
    for (key, at, by, words) in taken.chain(waiting) {
        // A capture is named once, however many signals it has.
        if named.insert(key) {
            let quoted = quote(words);
            next.push(json!({
                "key": key,
                "at": at,
                "asserted_by": by,
                "words": secret::shown(words).unwrap_or(UNSHOWN),
                "why": format!("{quoted} came after the press, and is for the next sort"),
            }));
        }
    }
    let behind = behind.map(|why| {
        format!(
            "the computer {machine} does not hold yet what the cloud holds, so newer words may be \
             missing from this sort: {why}"
        )
    });
    json!({
        "drive": taker.inbox.drive.as_str(),
        "signals": batch.iter().map(Unmoved::entry).collect::<Vec<Value>>(),
        "within_seconds": within.as_secs(),
        "pressed_at": pressed.map(|pressed| pressed.to_string()),
        "behind": behind,
        "untaken": untaken,
        "next": next,
    })
}

/// The first line of `words` in quotes, cut at [`QUOTED`] characters, or
/// [`UNSHOWN`] where they hold a secret.
fn quote(words: &str) -> String {
    let Some(words) = secret::shown(words) else {
        return UNSHOWN.to_string();
    };
    let line = words.trim().lines().next().unwrap_or_default();
    let cut: String = line.chars().take(QUOTED).collect();
    let more = if cut.len() < words.trim().len() {
        "…"
    } else {
        ""
    };
    format!("\"{cut}{more}\"")
}

/// What `answer`, which [`cut`] gave, says to a person of what is not in
/// the batch: one sentence for each.
pub fn said(answer: &Value) -> Vec<String> {
    let whys = ["untaken", "next"]
        .into_iter()
        .filter_map(|list| answer[list].as_array())
        .flatten()
        .map(|entry| &entry["why"]);
    std::iter::once(&answer["behind"])
        .chain(whys)
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::cloud::TOKEN;
    use weir_resident::kit::Cloud;
    use weir_resident::store::DriveId;

    use super::*;
    use crate::events::Event;
    use crate::host::Inbox;
    use crate::store::drive::local;
    use crate::store::fixture::{mcp_offer, palette_offer, MCP, PALETTE};
    use crate::store::open::tests::attach_at;
    use crate::store::open::STORE;
    use crate::store::Scratch;

    /// Between the palette's offer, of 09:00, and `mcp`'s, of 09:05.
    const PRESSED: &str = "2026-12-15T09:02:00Z";

    fn inbox(scratch: &Scratch, drive: DriveId) -> Inbox {
        Inbox {
            drive,
            bank: scratch.dir.path().join("bank"),
            state: scratch.dir.path().join("adapters"),
        }
    }

    fn offer(scratch: &Scratch, events: &[(String, Value)]) {
        let held = scratch.stores.hold(&local()).unwrap();
        for (name, args) in events {
            held.commit(Event::read(name, args.clone()).unwrap())
                .unwrap();
        }
        held.shut();
    }

    fn cut_of(scratch: &Scratch, drive: DriveId, pressed: Option<&str>, within: Duration) -> Value {
        let inbox = inbox(scratch, drive.clone());
        let taker = Taker {
            inbox: &inbox,
            stores: &scratch.stores,
            machine: "altair",
            limit: None,
        };
        let kept = Kept {
            drive,
            stored: true,
        };
        let pressed = pressed.map(|at| at.parse().unwrap());
        cut(&taker, &kept, pressed, within).unwrap()
    }

    /// The `field` of each entry of `list`.
    fn each<'a>(answer: &'a Value, list: &str, field: &str) -> Vec<&'a str> {
        let entries = answer[list].as_array().unwrap();
        entries
            .iter()
            .map(|entry| entry[field].as_str().unwrap())
            .collect()
    }

    /// (curation, "Words that still wait at the press").
    #[test]
    fn what_waits_is_taken_before_the_cut() {
        let scratch = Scratch::new();
        offer(&scratch, &[palette_offer(), mcp_offer()]);
        let answer = cut_of(&scratch, local(), None, WITHIN);
        let signals = [format!("{PALETTE}#1"), format!("{MCP}#1")];
        assert_eq!(each(&answer, "signals", "signal"), signals);
        assert_eq!(said(&answer), Vec::<String>::new(), "{answer}");
    }

    /// (curation, "An offer that the computer refuses").
    #[test]
    fn a_refused_offer_is_named_beside_the_list() {
        let scratch = Scratch::new();
        let bank = scratch.dir.path().join("bank");
        std::fs::create_dir_all(&bank).unwrap();
        std::fs::write(bank.join("palette"), "not a folder").unwrap();
        offer(&scratch, &[palette_offer(), mcp_offer()]);
        let answer = cut_of(&scratch, local(), None, WITHIN);
        assert_eq!(each(&answer, "signals", "signal"), [format!("{MCP}#1")]);
        assert_eq!(each(&answer, "untaken", "key"), [PALETTE]);
        assert_eq!(each(&answer, "untaken", "state"), ["refused"]);
        let said = said(&answer);
        assert_eq!(said.len(), 1, "{said:?}");
        for word in ["Globex asked", "altair refused it", "bank"] {
            assert!(said[0].contains(word), "{said:?}");
        }
    }

    /// An offer that holds a secret, which a store of another build can hold,
    /// is named by its key and its place, and its words stand nowhere, whether
    /// it was refused, waits or came after the press (curation, "An offer that
    /// holds a secret"; offer-intake, "An offer that holds a secret").
    #[test]
    fn an_offer_that_holds_a_secret_is_named_without_its_words() {
        let scratch = Scratch::new();
        let inbox = inbox(&scratch, local());
        let taker = Taker {
            inbox: &inbox,
            stores: &scratch.stores,
            machine: "altair",
            limit: None,
        };
        let secret = crate::secret::tests::token();
        offer(&scratch, &[palette_offer()]);
        let mut read = scratch.stores.read(&local()).unwrap();
        read.offers[0].words = format!("Für 🛒:\nuse {secret} there");
        let why = offers::form(read.waiting()[0], &inbox.bank).unwrap_err();
        assert!(!inbox.bank.exists(), "the offer was banked");
        for word in ["`/words`", "line 2", "a token with a known opening"] {
            assert!(why.contains(word), "{why}");
        }
        let refused = BTreeMap::from([(PALETTE.to_string(), why)]);
        let before = Some("2026-12-15T08:00:00Z".parse().unwrap());
        for (list, pressed, refused) in [
            ("untaken", None, &refused),
            ("untaken", None, &BTreeMap::new()),
            ("next", before, &BTreeMap::new()),
        ] {
            let answer = answer(&taker, &read, pressed, WITHIN, None, refused);
            assert_eq!(each(&answer, list, "key"), [PALETTE]);
            assert_eq!(each(&answer, list, "words"), [UNSHOWN]);
            assert!(said(&answer)[0].starts_with(UNSHOWN), "{answer}");
            let text = answer.to_string();
            for from in 0..=secret.len() - 8 {
                assert!(!text.contains(&secret[from..from + 8]), "{list}");
            }
        }
    }

    /// (curation, "A tick that does not end in time").
    #[test]
    fn an_offer_that_a_tick_holds_up_names_its_computer() {
        let scratch = Scratch::new();
        offer(&scratch, &[palette_offer()]);
        let _turn = state::turn(&inbox(&scratch, local()).state).unwrap();
        let answer = cut_of(&scratch, local(), None, Duration::from_secs(1));
        assert_eq!(answer["signals"], json!([]));
        assert_eq!(answer["within_seconds"], 1);
        assert_eq!(each(&answer, "untaken", "state"), ["waits"]);
        assert_eq!(each(&answer, "untaken", "computer"), ["altair"]);
        let why = each(&answer, "untaken", "why")[0];
        assert!(why.contains("within 1 seconds"), "{why}");
        assert_eq!(scratch.events(), ["v1.CaptureOffered"]);
    }

    /// Words from after the press are the next sort's, whether a tick took
    /// them or not, and nothing waits for them
    /// (curation, "Words from after the press").
    #[test]
    fn what_came_after_the_press_is_the_next_sorts() {
        let scratch = Scratch::new();
        offer(&scratch, &[palette_offer(), mcp_offer()]);
        for _ in 0..2 {
            let answer = cut_of(&scratch, local(), Some(PRESSED), WITHIN);
            assert_eq!(each(&answer, "signals", "signal"), [format!("{PALETTE}#1")]);
            assert_eq!(answer["untaken"], json!([]));
            assert_eq!(each(&answer, "next", "key"), [MCP]);
        }
        let scratch = Scratch::new();
        offer(&scratch, &[mcp_offer()]);
        let _turn = state::turn(&inbox(&scratch, local()).state).unwrap();
        let answer = cut_of(&scratch, local(), Some(PRESSED), WITHIN);
        assert_eq!(answer["untaken"], json!([]));
        assert_eq!(each(&answer, "next", "key"), [MCP]);
    }

    /// The cloud holds the offer, and the copy has it before the cut. Where
    /// the cloud does not answer, the answer says so and is given all the
    /// same (curation, "Words that only the cloud holds", "A cloud that does
    /// not answer").
    #[test]
    fn what_only_the_cloud_holds_is_taken_or_said_to_be_missing() {
        for answers in [true, false] {
            let mut scratch = Scratch::new();
            let cloud = scratch.stores.block_on(Cloud::serve());
            let folder = scratch.stores.accounts.folder().to_path_buf();
            attach_at(&cloud.origin, &folder, "acc-a", &[("d1", None)], &[STORE]);
            let tokens = cloud.attached(scratch.dir.path(), "acc-a").tokens;
            scratch.stores.accounts = scratch.stores.accounts.clone().given(tokens);
            let (name, args) = palette_offer();
            cloud.write(&name, args);
            if !answers {
                scratch.stores = scratch.stores.clone().waiting(Duration::from_millis(500));
                cloud.hold_pulls_of(TOKEN);
            }
            let answer = cut_of(&scratch, DriveId::new("d1").unwrap(), None, WITHIN);
            let taken = each(&answer, "signals", "signal");
            if answers {
                assert_eq!(taken, [format!("{PALETTE}#1")]);
                assert_eq!(answer["behind"], Value::Null);
            } else {
                assert!(taken.is_empty(), "{answer}");
                let behind = answer["behind"].as_str().unwrap();
                for word in ["the computer altair", "has not caught up"] {
                    assert!(behind.contains(word), "{behind}");
                }
            }
        }
    }

    #[test]
    fn a_quote_is_one_line_cut_short() {
        assert_eq!(quote("One page.\n"), "\"One page.\"");
        assert_eq!(quote("One page.\nAnd more."), "\"One page.…\"");
        let long = "é".repeat(QUOTED + 1);
        assert_eq!(quote(&long), format!("\"{}…\"", "é".repeat(QUOTED)));
    }
}
