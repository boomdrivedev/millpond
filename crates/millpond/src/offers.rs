//! The offers of a member's words. A member's words from the drive's
//! palette, or from their agent through the cloud's MCP server, reach the
//! drive's store as a `v5.CaptureOffered`, which the cloud writes for the
//! member and millpond never does
//! (words-the-control-plane-takes-are-offered-to-the-inbox,
//! every-source-reaches-the-inbox-as-a-capture). Each offer becomes one
//! capture: keyed `<surface>/<delivery>`, of the source that is its
//! surface, with the offer's time and no title or link (12), its own
//! signal the words whole, of the kind `ask`, asserted by the member, and
//! its raw material the offer as the store holds it, [`RAW`] (14 to 16).
//! The capture states the fact [`FACT`], `true` or `false`, as the offer
//! marks it, never read from the words
//! (intent-marks-a-capture-as-a-new-intent).

use std::path::Path;

use serde_json::json;

use crate::notes::Line;
use crate::store::read::Offered;

/// The raw file of an offer's capture, in its own raw place.
pub const RAW: &str = "offer.json";

/// The stated fact that says whether the member marked the words as a new
/// intent.
pub const FACT: &str = "new_intent";

/// The surface of the drive's palette.
const PALETTE: &str = "palette";

/// Who asks, and where: the member, in the palette, or through the client
/// the offer names, or the MCP server where it names none.
fn assertion(offer: &Offered) -> String {
    let member = &offer.member;
    match (offer.surface.as_str(), &offer.client) {
        (PALETTE, _) => format!("{member} asks this in the palette."),
        (_, Some(client)) => format!("{member} asks this through {client}."),
        (_, None) => format!("{member} asks this through the MCP server."),
    }
}

/// Forms `offer`'s capture: its raw file [`RAW`], the offer's fields
/// pretty-printed with a closing newline, written into a raw place of its
/// own under `raw`, the folder of its key; and its capture-contract line,
/// keyed `<surface>/<delivery>`, its source the surface, its event time
/// the offer's, with no title or link, the own excerpt of the words, and
/// the fact [`FACT`].
pub fn form(offer: &Offered, raw: &Path) -> Result<Line, String> {
    let place = raw.join(&offer.key);
    let text = serde_json::to_string_pretty(&offer.fields()).map_err(|e| e.to_string())? + "\n";
    std::fs::create_dir_all(&place)
        .and_then(|()| std::fs::write(place.join(RAW), text))
        .map_err(|error| format!("{}: {error}", place.display()))?;
    let line = json!({"capture": {
        "key": offer.key,
        "source": offer.surface,
        "event_at": offer.at,
        "raw": [RAW],
        "excerpt": {
            "text": offer.words,
            "kind": "ask",
            "asserted_by": offer.member,
            "assertion": assertion(offer),
            "subjects": [offer.surface],
            "argues_with": [],
            "position": "words",
        },
        "facts": {FACT: offer.new_intent},
    }});
    Ok(Line {
        key: offer.key.clone(),
        line: line.to_string(),
        raw: place,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::Value;
    use weir_capture::{read_line, Nature, Offer};

    use super::*;
    use crate::store::fixture::{mcp_offer, palette_offer, MCP, PALETTE as PALETTE_KEY};
    use crate::store::read::lay;

    /// The offer the event `event` makes, as the read keeps it.
    fn offered(event: (String, Value)) -> Offered {
        let (name, args) = event;
        lay(&[(1, name, args)]).unwrap().offers.remove(0)
    }

    /// The capture of `line`, as weir reads it.
    fn read(line: &Line) -> Offer {
        match read_line(&line.line).unwrap() {
            weir_capture::Line::Offer(offer) => offer,
            other => panic!("{other:?}"),
        }
    }

    /// The values `offer` states of the fact [`FACT`].
    fn marked(offer: &Offer) -> Vec<weir_policy::Value> {
        offer.facts.get(FACT).unwrap_or_default().to_vec()
    }

    /// The palette's offer forms a line keyed by its surface and its
    /// delivery, of the source `palette`, at the offer's time, with no title
    /// or link, its own signal the member's ask in the palette, the fact
    /// `new_intent` false, and the offer whole as `offer.json` (offer-intake,
    /// "The capture's record", "The palette's words", "An offer not
    /// marked").
    #[test]
    fn a_palette_offer_forms_its_line() {
        let raw = tempfile::tempdir().unwrap();
        let line = form(&offered(palette_offer()), raw.path()).unwrap();
        assert_eq!(line.key, PALETTE_KEY);
        assert_eq!(line.raw, raw.path().join(PALETTE_KEY));
        let offer = read(&line);
        assert_eq!(offer.key.as_str(), PALETTE_KEY);
        assert_eq!(offer.source, "palette");
        assert_eq!(offer.event_at, "2026-12-15T09:00:00Z");
        assert_eq!(offer.title, None);
        assert_eq!(offer.url, None);
        assert_eq!(offer.raw, ["offer.json"]);
        let excerpt = offer.excerpt.clone().unwrap();
        assert_eq!(excerpt.text, "Globex asked whether exports can run nightly");
        assert_eq!(excerpt.kind, Nature::Ask);
        assert_eq!(excerpt.asserted_by, "member-7f3a");
        assert_eq!(excerpt.assertion, "member-7f3a asks this in the palette.");
        assert_eq!(excerpt.subjects, ["palette"]);
        assert!(excerpt.argues_with.is_empty(), "{:?}", excerpt.argues_with);
        assert_eq!(excerpt.position, "words");
        assert_eq!(marked(&offer), [weir_policy::Value::Bool(false)]);
        let text = fs::read_to_string(line.raw.join(RAW)).unwrap();
        assert!(text.ends_with("}\n"), "{text}");
        let material: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(material, palette_offer().1);
    }

    /// `mcp`'s offer names its client in its assertion, its subject is
    /// `mcp`, and it states `new_intent` true (offer-intake, "Words through
    /// the MCP server", "An offer marked as a new intent").
    #[test]
    fn an_mcp_offer_names_its_client_and_its_mark() {
        let raw = tempfile::tempdir().unwrap();
        let line = form(&offered(mcp_offer()), raw.path()).unwrap();
        assert_eq!(line.key, MCP);
        let offer = read(&line);
        assert_eq!(offer.source, "mcp");
        assert_eq!(offer.event_at, "2026-12-15T09:05:00Z");
        let excerpt = offer.excerpt.clone().unwrap();
        assert_eq!(excerpt.text, "Globex wants orders exported as CSV");
        assert_eq!(
            excerpt.assertion,
            "member-7f3a asks this through Claude Code."
        );
        assert_eq!(excerpt.subjects, ["mcp"]);
        assert_eq!(marked(&offer), [weir_policy::Value::Bool(true)]);
        let text = fs::read_to_string(line.raw.join(RAW)).unwrap();
        let material: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(material, mcp_offer().1);
    }

    /// `mcp`'s offer that names no client asserts the ask through the MCP
    /// server.
    #[test]
    fn an_mcp_offer_with_no_client_names_the_mcp_server() {
        let raw = tempfile::tempdir().unwrap();
        let (name, mut args) = mcp_offer();
        args["client"] = Value::Null;
        let line = form(&offered((name, args)), raw.path()).unwrap();
        let excerpt = read(&line).excerpt.unwrap();
        assert_eq!(
            excerpt.assertion,
            "member-7f3a asks this through the MCP server."
        );
        assert_eq!(excerpt.subjects, ["mcp"]);
    }
}
