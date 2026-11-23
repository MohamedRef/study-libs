use std::collections::BTreeMap;

use rusqlite::{Connection, MAIN_DB, params};
use serde_json::{Value, json};

use crate::stable_id;

/// Product-defined note data ready for the Anki schema. The app determines
/// the note model, deck, formatted fields and cloze ordinals.
pub struct CollectionNote<'a> {
    pub guid: &'a str,
    pub model_id: i64,
    pub deck_id: i64,
    pub fields: &'a [String],
    pub tags: &'a [String],
    pub card_ordinals: Vec<u32>,
}

/// Anki's duplicate check: the first 8 hex digits of the SHA-1 of the
/// first field without HTML.
fn checksum(field: &str) -> i64 {
    let mut text = String::new();
    let mut in_tag = false;
    for ch in field.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    stable_id(text.trim())
}

fn deck_json(id: i64, name: &str, desc: &str, now_s: i64) -> Value {
    json!({
        "collapsed": false, "conf": 1, "desc": desc, "dyn": 0, "extendNew": 0, "extendRev": 50,
        "id": id, "mod": now_s, "name": name, "usn": -1,
        "lrnToday": [0, 0], "newToday": [0, 0], "revToday": [0, 0], "timeToday": [0, 0]
    })
}

const SCHEMA: &str = "
CREATE TABLE col (id integer primary key, crt integer not null, mod integer not null, scm integer not null,
  ver integer not null, dty integer not null, usn integer not null, ls integer not null, conf text not null,
  models text not null, decks text not null, dconf text not null, tags text not null);
CREATE TABLE notes (id integer primary key, guid text not null, mid integer not null, mod integer not null,
  usn integer not null, tags text not null, flds text not null, sfld integer not null, csum integer not null,
  flags integer not null, data text not null);
CREATE TABLE cards (id integer primary key, nid integer not null, did integer not null, ord integer not null,
  mod integer not null, usn integer not null, type integer not null, queue integer not null, due integer not null,
  ivl integer not null, factor integer not null, reps integer not null, lapses integer not null, left integer not null,
  odue integer not null, odid integer not null, flags integer not null, data text not null);
CREATE TABLE revlog (id integer primary key, cid integer not null, usn integer not null, ease integer not null,
  ivl integer not null, lastIvl integer not null, factor integer not null, time integer not null, type integer not null);
CREATE TABLE graves (usn integer not null, oid integer not null, type integer not null);
CREATE INDEX ix_notes_usn on notes (usn);
CREATE INDEX ix_cards_usn on cards (usn);
CREATE INDEX ix_revlog_usn on revlog (usn);
CREATE INDEX ix_cards_nid on cards (nid);
CREATE INDEX ix_cards_sched on cards (did, queue, due);
CREATE INDEX ix_revlog_cid on revlog (cid);
CREATE INDEX ix_notes_csum on notes (csum);
";

/// genanki's collection config and default deck options.
const CONF: &str = r#"{"activeDecks":[1],"addToCur":true,"collapseTime":1200,"curDeck":1,"curModel":null,"dueCounts":true,"estTimes":true,"newBury":true,"newSpread":0,"nextPos":1,"sortBackwards":false,"sortType":"noteFld","timeLim":0}"#;
const DCONF: &str = r#"{"1":{"autoplay":true,"id":1,"lapse":{"delays":[10],"leechAction":0,"leechFails":8,"minInt":1,"mult":0},"maxTaken":60,"mod":0,"name":"Default","new":{"bury":true,"delays":[1,10],"initialFactor":2500,"ints":[1,4,7],"order":1,"perDay":20,"separate":true},"replayq":true,"rev":{"bury":true,"ease4":1.3,"fuzz":0.05,"ivlFct":1,"maxIvl":36500,"minSpace":1,"perDay":100},"timer":0,"usn":0}}"#;

/// Encode a schema-11 collection in memory. The app packages the resulting
/// bytes with its own ZIP and media policy.
pub fn encode_collection<'a>(
    models: &BTreeMap<String, Value>,
    decks: &[(i64, String, String)],
    notes: impl IntoIterator<Item = CollectionNote<'a>>,
    now_ms: i64,
) -> Result<Vec<u8>, String> {
    let now_s = now_ms / 1000;
    let mut db = Connection::open_in_memory().map_err(|error| error.to_string())?;
    db.execute_batch(SCHEMA)
        .map_err(|error| error.to_string())?;

    let mut deck_rows = BTreeMap::from([("1".to_owned(), deck_json(1, "Default", "", now_s))]);
    for (id, name, description) in decks {
        deck_rows.insert(id.to_string(), deck_json(*id, name, description, now_s));
    }
    db.execute(
        "INSERT INTO col VALUES (1, ?1, ?2, ?2, 11, 0, 0, 0, ?3, ?4, ?5, ?6, '{}')",
        params![
            now_s - now_s % 86_400,
            now_ms,
            CONF,
            serde_json::to_string(models).map_err(|error| error.to_string())?,
            serde_json::to_string(&deck_rows).map_err(|error| error.to_string())?,
            DCONF,
        ],
    )
    .map_err(|error| error.to_string())?;

    let tx = db
        .unchecked_transaction()
        .map_err(|error| error.to_string())?;
    let mut next_id = now_ms;
    let mut due = 0;
    for note in notes {
        let first = note
            .fields
            .first()
            .ok_or("Anki notes must have a sorting field")?;
        let nid = next_id;
        next_id += 1;
        tx.execute(
            "INSERT INTO notes VALUES (?1, ?2, ?3, ?4, -1, ?5, ?6, ?7, ?8, 0, '')",
            params![
                nid,
                note.guid,
                note.model_id,
                now_s,
                format!(" {} ", note.tags.join(" ")),
                note.fields.join("\x1f"),
                first,
                checksum(first),
            ],
        )
        .map_err(|error| error.to_string())?;
        for ordinal in note.card_ordinals {
            due += 1;
            tx.execute(
                "INSERT INTO cards VALUES (?1, ?2, ?3, ?4, ?5, -1, 0, 0, ?6, 0, 0, 0, 0, 0, 0, 0, 0, '')",
                params![next_id, nid, note.deck_id, ordinal, now_s, due],
            )
            .map_err(|error| error.to_string())?;
            next_id += 1;
        }
    }
    tx.commit().map_err(|error| error.to_string())?;
    Ok(db
        .serialize(MAIN_DB)
        .map_err(|error| error.to_string())?
        .to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_deterministic_collection_and_rejects_notes_without_fields() {
        let decks = [(5, "Study::Lesson".to_owned(), String::new())];
        let models = BTreeMap::from([("27".to_owned(), json!({"id": 27, "name": "Fixture"}))]);
        let fields = ["<b>Prompt</b>".to_owned(), "Answer".to_owned()];
        let tags = ["approved".to_owned()];
        let time = 1_793_610_000_000;
        let encode = |fields| {
            encode_collection(
                &models,
                &decks,
                [CollectionNote {
                    guid: "existing-guid",
                    model_id: 27,
                    deck_id: 5,
                    fields,
                    tags: &tags,
                    card_ordinals: vec![0, 2],
                }],
                time,
            )
        };
        let collection = encode(&fields).unwrap();
        assert!(collection.starts_with(b"SQLite format 3\0"));
        assert_eq!(collection, encode(&fields).unwrap());
        assert_eq!(
            encode(&[]),
            Err("Anki notes must have a sorting field".to_owned())
        );
    }
}
