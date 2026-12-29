//! Who may say that a version is a security fix, and in which form
//! (instant-updates-have-brakes-alerts-and-an-off-switch). A version that
//! answers an advisory passes its repository's number of the day, so
//! millpond takes that word only of an adapter that the drive's settings
//! trust for it, `advisories = true` in the adapter's own table, and only
//! where it is an advisory's name in one of the forms of [`YEARLY`] and
//! [`GHSA`].

use std::collections::{BTreeMap, BTreeSet};

use weir_capture::{CameIn, Capture, SignalId};
use weir_signals::InboxAt;

use crate::updates::stated;

/// The fact by which a release states the advisories that it answers.
const ADVISORIES: &str = "advisories";

/// The words that headwater states in [`ADVISORIES`] in place of an
/// advisory's name. Its default rules read the same four as no advisory.
pub const NO_ADVISORY: [&str; 4] = ["none", "unread", "known to no lookup", "pin unknown"];

/// Each database that names an advisory `<database>-<year>-<number>`, with
/// the fewest digits of its number. With [`GHSA`] this is the one list of
/// the forms that count, and `site/src/content/docs/how-it-works.mdx` says
/// the same to a person.
pub const YEARLY: [(&str, usize); 9] = [
    ("CVE", 4),
    ("GO", 4),
    ("GSD", 1),
    ("HSEC", 4),
    ("MAL", 1),
    ("OSV", 1),
    ("PYSEC", 1),
    ("RSEC", 1),
    ("RUSTSEC", 4),
];

/// GitHub's database, which names an advisory by three groups of four of
/// [`GHSA_LETTERS`].
pub const GHSA: &str = "GHSA";

const GHSA_LETTERS: &str = "23456789cfghjmpqrvwx";

/// The most digits of a number, which is what CVE allows.
const DIGITS: usize = 19;

/// Whether `text` is an advisory's name, whole and in its database's own
/// letters.
pub fn is_name(text: &str) -> bool {
    let Some((database, rest)) = text.split_once('-') else {
        return false;
    };
    if database == GHSA {
        let groups: Vec<&str> = rest.split('-').collect();
        return groups.len() == 3
            && groups.iter().all(|group| {
                group.len() == 4 && group.chars().all(|letter| GHSA_LETTERS.contains(letter))
            });
    }
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    YEARLY.iter().any(|(named, fewest)| {
        database == *named
            && rest.split_once('-').is_some_and(|(year, number)| {
                year.len() == 4
                    && digits(year)
                    && (*fewest..=DIGITS).contains(&number.len())
                    && digits(number)
            })
    })
}

/// The adapters that a drive's settings trust for advisories, each with the
/// one host that it runs on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trusted(pub BTreeMap<String, String>);

impl Trusted {
    /// Whether a run of a trusted adapter, on the host that the settings name
    /// for it, brought `capture`. A run that the host's own settings did not
    /// vouch for has another name ([`crate::run::WITHOUT_TRUST`]). What a command, a member or an import
    /// handed in came by no run, whatever its source says.
    pub fn brought(&self, capture: &Capture) -> bool {
        match &capture.came_in {
            CameIn::Run(adapter) => self.0.get(adapter) == Some(&capture.machine),
            CameIn::Intake | CameIn::Import(_) => false,
        }
    }
}

/// What the captures of one start state of advisories.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Advisories {
    /// Each advisory that a trusted adapter names, once.
    pub answered: Vec<String>,
    /// Each other text that a trusted adapter states there, once: neither an
    /// advisory's name nor one of [`NO_ADVISORY`]. It counts as none.
    pub unknown: Vec<String>,
}

impl Advisories {
    /// What the captures of `signals` state, where one of `trusted` brought
    /// them and the signal is none of `untrusted`.
    pub fn of(
        inbox: &InboxAt,
        signals: &[SignalId],
        trusted: &Trusted,
        untrusted: &BTreeSet<String>,
    ) -> Advisories {
        let mut found = Advisories::default();
        for signal in signals {
            let Some(capture) = inbox.capture(&signal.key) else {
                continue;
            };
            if !trusted.brought(capture) || untrusted.contains(&signal.to_string()) {
                continue;
            }
            for value in stated(capture, ADVISORIES) {
                let to = if is_name(&value) {
                    &mut found.answered
                } else if NO_ADVISORY.contains(&value.as_str()) {
                    continue;
                } else {
                    &mut found.unknown
                };
                if !to.contains(&value) {
                    to.push(value);
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each form that counts, and near misses of each, "no" and the four
    /// words among them (update-limit, "A word that names no advisory").
    #[test]
    fn only_a_databases_form_is_a_name() {
        for name in [
            "GHSA-35jh-r3h4-6jhm",
            "CVE-2021-23337",
            "CVE-2026-1234567",
            "RUSTSEC-2020-0071",
            "GO-2022-0969",
            "PYSEC-2021-1",
            "OSV-2020-111",
            "MAL-2024-1234",
            "GSD-2021-1000001",
            "HSEC-2023-0001",
            "RSEC-2023-1",
        ] {
            assert!(is_name(name), "{name}");
        }
        for word in [
            "",
            "no",
            "yes",
            "true",
            "critical",
            "GHSA",
            "GHSA-",
            "GHSA-35jh-r3h4",
            "GHSA-35jh-r3h4-6jhm-6jhm",
            "GHSA-35JH-R3H4-6JHM",
            "GHSA-aaaa-bbbb-cccc",
            "ghsa-35jh-r3h4-6jhm",
            "CVE-2021-233",
            "CVE-21-23337",
            "CVE-2021-23337 ",
            "CVE-2021-23337\n",
            "CVE-2021-2333x",
            "CVE-2021-12345678901234567890",
            "cve-2021-23337",
            "ACME-2021-23337",
            "fixes CVE-2021-23337",
        ]
        .into_iter()
        .chain(NO_ADVISORY)
        {
            assert!(!is_name(word), "{word:?}");
        }
    }
}
