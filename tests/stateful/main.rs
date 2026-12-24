//! Runs sequences of real commands against a Yoto API that keeps state, and
//! checks the cards it holds afterwards.

mod twin;

use serde_json::{Value, json};
use twin::{OWNER, SERVER_TIME, Twin};

const DEFAULT_ICON: &str = "yoto:#aUm9i3ex3qqAMYBv-i-O-pYMKuMJGICtR3Vhf289u2Q";
const ICON: &str = "yoto:#7Wt--qhx9t7PCSC8WBmGKJvlG53Z1uk7bN1dE9wGWJ0";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn track(key: &str, title: &str, label: &str) -> Value {
    json!({
        "key": key, "title": title, "trackUrl": format!("yoto:#{title}"), "duration": 60.0,
        "fileSize": 1000, "format": "aac", "type": "audio", "channels": "stereo",
        "overlayLabel": label, "display": {"icon16x16": DEFAULT_ICON}
    })
}

fn chapter(key: &str, title: &str, label: &str, tracks: Vec<Value>) -> Value {
    json!({
        "key": key, "title": title, "overlayLabel": label, "tracks": tracks,
        "display": {"icon16x16": DEFAULT_ICON}
    })
}

fn playlist() -> Value {
    let mut card = json!({
        "cardId": "abc12",
        "title": "Boer Boris",
        "slug": "boer-boris",
        "createdAt": "2026-10-01T10:00:00.000Z",
        "updatedAt": "2026-10-02T10:00:00.000Z",
        "userId": OWNER,
        "content": {
            "playbackType": "linear",
            "config": {"autoadvance": "next", "resumeTimeout": 2592000},
            "chapters": [
                chapter("01", "Een", "1", vec![track("01", "Een", "1")]),
                chapter("02", "Lied", "2", vec![
                    track("01", "Couplet", "2"),
                    track("02", "Refrein", "R"),
                ]),
                chapter("03", "Toegift", "T", vec![track("01", "Toegift", "T")]),
                chapter("04", "Slot", "4", vec![track("01", "Slot", "4")]),
            ],
        },
        "metadata": {
            "author": "Ted", "authors": ["Ted"], "category": "music",
            "cover": {"imageL": "https://cdn.example.com/c.png"},
            "media": {"duration": 300.0, "fileSize": 5000, "hasStreams": false},
        },
    });
    // Fields this CLI knows nothing about must survive a rewrite.
    card["content"]["chapters"][1]["display"]["future_field"] = json!(1);
    card["content"]["chapters"][1]["tracks"][0]["future_field"] = json!({"nested": [1, 2]});
    card
}

/// Other playlists listed before the one under test.
fn seeded() -> (Twin, Vec<Value>) {
    let twin = Twin::start();
    let others: Vec<Value> = ["zzz01", "zzz02"]
        .iter()
        .map(|id| {
            let mut card = playlist();
            card["cardId"] = json!(id);
            card
        })
        .collect();
    for card in &others {
        twin.seed(card.clone());
    }
    twin.seed(playlist());
    (twin, others)
}

/// What the fake holds once `card` has been saved.
fn saved(card: &Value) -> Value {
    let mut card = card.clone();
    card["updatedAt"] = json!(SERVER_TIME);
    card
}

fn chapters(card: &mut Value) -> &mut Vec<Value> {
    card["content"]["chapters"].as_array_mut().unwrap()
}

fn relabel(chapter: &mut Value, label: &str) {
    let old = chapter["overlayLabel"].clone();
    chapter["overlayLabel"] = json!(label);
    for t in chapter["tracks"].as_array_mut().unwrap() {
        if t["overlayLabel"] == old {
            t["overlayLabel"] = json!(label);
        }
    }
}

#[test]
fn chapter_changes_accumulate_and_keep_everything_else() {
    let (twin, others) = seeded();
    let mut expected = playlist();
    let check = |expected: &Value, step: &str| {
        assert_eq!(twin.card("abc12"), saved(expected), "after {step}");
    };

    twin.ok(&[
        "content", "chapter", "rename", "abc12", "2", "Samen", "--yes",
    ]);
    chapters(&mut expected)[1]["title"] = json!("Samen");
    check(&expected, "renaming a chapter of two tracks");

    twin.ok(&[
        "content", "chapter", "rename", "abc12", "1", "Begin", "--yes",
    ]);
    chapters(&mut expected)[0]["title"] = json!("Begin");
    chapters(&mut expected)[0]["tracks"][0]["title"] = json!("Begin");
    check(&expected, "renaming a chapter of one track");

    twin.ok(&["content", "chapter", "icon", "abc12", "2", ICON, "--yes"]);
    let lied = &mut chapters(&mut expected)[1];
    lied["display"]["icon16x16"] = json!(ICON);
    for t in lied["tracks"].as_array_mut().unwrap() {
        t["display"]["icon16x16"] = json!(ICON);
    }
    check(&expected, "setting an icon");

    twin.ok(&["content", "chapter", "move", "abc12", "4", "1", "--yes"]);
    let list = chapters(&mut expected);
    let slot = list.remove(3);
    list.insert(0, slot);
    for (i, label) in [(0, "1"), (1, "2"), (2, "3")] {
        relabel(&mut list[i], label);
    }
    check(&expected, "moving a chapter");

    twin.ok(&["content", "chapter", "delete", "abc12", "1", "3", "--yes"]);
    let list = chapters(&mut expected);
    list.remove(2);
    list.remove(0);
    relabel(&mut list[0], "1");
    expected["metadata"]["media"] = json!({
        "duration": 120.0, "fileSize": 2000, "readableFileSize": 0.0, "hasStreams": false
    });
    check(&expected, "deleting two chapters");

    let dir = twin.folder("Extra", &[("01 - Nieuw.mp3", "nieuw")]);
    let out = twin.ok(&["content", "append", "abc12", &dir, "--yes"]);
    assert_eq!(out["uploaded"], 1);
    let card = twin.card("abc12");
    let added = card["content"]["chapters"][2].clone();
    assert_eq!(added["title"], "Nieuw");
    assert_eq!(added["overlayLabel"], "3");
    assert_eq!(added["tracks"][0]["overlayLabel"], "3");
    assert!(
        added["tracks"][0]["trackUrl"]
            .as_str()
            .unwrap()
            .starts_with("yoto:#t-"),
        "{added}"
    );
    assert!(added["key"] != "01" && added["key"] != "03", "{added}");
    chapters(&mut expected).push(added);
    // 5 bytes of ID3 header and "nieuw", 30 seconds as the fake transcodes it.
    expected["metadata"]["media"] = json!({
        "duration": 150.0, "fileSize": 2010, "readableFileSize": 0.0, "hasStreams": false
    });
    check(&expected, "appending");

    assert_eq!(twin.card("zzz01"), others[0]);
    assert_eq!(twin.card("zzz02"), others[1]);
}

#[test]
fn details_are_set_and_removed_without_losing_the_others() {
    let (twin, others) = seeded();
    let mut expected = playlist();

    twin.ok(&[
        "content",
        "edit",
        "abc12",
        "--title",
        "Boer Boris 2",
        "--read-by",
        "Ruben",
        "--description",
        "Over een boer",
        "--min-age",
        "3",
        "--max-age",
        "8",
        "--language",
        "nl",
        "--yes",
    ]);
    expected["title"] = json!("Boer Boris 2");
    let meta = &mut expected["metadata"];
    meta["narrators"] = json!(["Ruben"]);
    meta["description"] = json!("Over een boer");
    meta["minAge"] = json!(3);
    meta["maxAge"] = json!(8);
    meta["languages"] = json!(["nl"]);
    assert_eq!(twin.card("abc12"), saved(&expected), "after setting");

    twin.ok(&[
        "content",
        "edit",
        "abc12",
        "--description",
        "",
        "--author",
        "",
        "--yes",
    ]);
    let meta = expected["metadata"].as_object_mut().unwrap();
    meta.remove("description");
    meta.remove("author");
    meta.insert("authors".into(), json!([]));
    assert_eq!(twin.card("abc12"), saved(&expected), "after removing");

    assert_eq!(twin.card("zzz01"), others[0]);
    assert_eq!(twin.card("zzz02"), others[1]);
}

/// A title changed in the app while audio uploads is not saved over, even
/// though the chapters are as they were.
#[test]
fn a_title_changed_elsewhere_during_an_append_is_kept() {
    let (twin, _) = seeded();
    twin.state().rename_during_upload = Some(("abc12".into(), "Elders".into()));
    let dir = twin.folder("Extra", &[("01 - Nieuw.mp3", "nieuw")]);
    assert_eq!(
        twin.fails(&["content", "append", "abc12", &dir, "--yes"]),
        "conflict"
    );
    let mut expected = playlist();
    expected["title"] = json!("Elders");
    assert_eq!(twin.card("abc12"), expected);
}

#[test]
fn a_playlist_can_be_uploaded_replaced_and_deleted() {
    let (twin, others) = seeded();
    let first = twin.folder("Een", &[("01 - a.mp3", "a"), ("02 - b.mp3", "bb")]);
    let created = twin.ok(&[
        "upload", &first, "--title", "Verhalen", "--author", "Ted", "--yes",
    ]);
    let id = created["card_id"].as_str().unwrap().to_string();
    let card = twin.card(&id);
    assert_eq!(card["title"], "Verhalen");
    assert_eq!(card["metadata"]["author"], "Ted");
    assert_eq!(card["metadata"]["media"]["duration"], 60.0);
    assert_eq!(card["metadata"]["media"]["fileSize"], 13);
    assert_eq!(card["content"]["chapters"][1]["title"], "b");

    // The second folder shares a file, which Yoto already has.
    let second = twin.folder("Twee", &[("01 - c.mp3", "ccc"), ("02 - a.mp3", "a")]);
    let replaced = twin.ok(&["upload", &second, "--replace", &id, "--yes"]);
    assert_eq!(replaced["uploaded"], 1);
    assert_eq!(replaced["reused"], 1);
    let card = twin.card(&id);
    assert_eq!(card["title"], "Twee");
    assert_eq!(card["content"]["chapters"][0]["title"], "c");
    assert_eq!(card["content"]["chapters"][1]["title"], "a");
    assert_eq!(twin.state().cards.len(), 4, "replacing adds no playlist");

    twin.ok(&["content", "delete", &id, "--yes"]);
    let mut left = others.clone();
    left.push(playlist());
    assert_eq!(twin.state().cards, left);
}

/// The playlist under test with every detail set, and fields this CLI does not
/// model.
fn detailed() -> Value {
    let mut card = playlist();
    card["content"]["future_setting"] = json!({"on": true});
    let meta = &mut card["metadata"];
    meta["narrators"] = json!(["Ruben"]);
    meta["description"] = json!("Over een boer");
    meta["minAge"] = json!(3);
    meta["maxAge"] = json!(8);
    meta["languages"] = json!(["nl"]);
    meta["future_field"] = json!({"nested": [1, 2]});
    card
}

fn replacing() -> (Twin, String) {
    let twin = Twin::start();
    twin.seed(detailed());
    let dir = twin.folder("Nieuw", &[("01 - c.mp3", "ccc"), ("02 - d.mp3", "d")]);
    (twin, dir)
}

/// Everything but the title, the chapters and the audio totals is what it was.
fn assert_details_kept(card: &Value, expected: &Value) {
    let mut card = card.clone();
    let titles: Vec<&str> = card["content"]["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["c", "d"]);
    // 5 bytes of ID3 header each, "ccc" and "d", 30 seconds as transcoded.
    assert_eq!(
        card["metadata"]["media"],
        json!({"duration": 60.0, "fileSize": 14, "readableFileSize": 0.0})
    );
    assert_eq!(card["title"], "Nieuw");
    let mut expected = saved(expected);
    for c in [&mut card, &mut expected] {
        c["title"] = Value::Null;
        c["content"]["chapters"] = Value::Null;
        c["metadata"]["media"] = Value::Null;
    }
    assert_eq!(card, expected);
}

#[test]
fn replacing_keeps_the_details_and_the_cover() {
    for no_cover in [false, true] {
        let (twin, dir) = replacing();
        let mut args = vec!["upload", &dir, "--replace", "abc12", "--yes"];
        if no_cover {
            std::fs::write(std::path::Path::new(&dir).join("cover.png"), PNG).unwrap();
            args.push("--no-cover");
        }

        let out = twin.ok(&args);

        assert_eq!(out["cover"], false);
        assert_details_kept(&twin.card("abc12"), &detailed());
    }
}

#[test]
fn replacing_applies_the_given_flags_and_removes_on_empty() {
    let (twin, dir) = replacing();

    twin.ok(&[
        "upload",
        &dir,
        "--replace",
        "abc12",
        "--author",
        "Ann",
        "--read-by",
        "",
        "--description",
        "",
        "--max-age",
        "9",
        "--yes",
    ]);

    let mut expected = detailed();
    let meta = expected["metadata"].as_object_mut().unwrap();
    meta.insert("author".into(), json!("Ann"));
    meta.insert("authors".into(), json!(["Ann"]));
    meta.insert("narrators".into(), json!([]));
    meta.insert("maxAge".into(), json!(9));
    meta.remove("description");
    assert_details_kept(&twin.card("abc12"), &expected);
}

#[test]
fn a_new_cover_replaces_the_old_one() {
    let (twin, dir) = replacing();
    std::fs::write(std::path::Path::new(&dir).join("cover.png"), PNG).unwrap();

    let out = twin.ok(&["upload", &dir, "--replace", "abc12", "--yes"]);

    assert_eq!(out["cover"], true);
    let mut expected = detailed();
    expected["metadata"]["cover"] = json!({"imageL": "https://cdn.example.com/upload1.png"});
    assert_details_kept(&twin.card("abc12"), &expected);
}

#[test]
fn remove_cover_removes_only_the_cover_and_sends_no_new_one() {
    let mut expected = detailed();
    expected["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("cover");

    let (twin, dir) = replacing();
    std::fs::write(std::path::Path::new(&dir).join("cover.png"), PNG).unwrap();
    let args = ["upload", &dir, "--replace", "abc12", "--remove-cover"];

    let text = twin.text(&[&args[..], &["--dry-run"]].concat());
    assert!(
        text.contains("not given or removed here stay as they are.\nRemoves: cover\n"),
        "{text}"
    );
    assert!(!text.contains("cover.png"), "{text}");
    assert_eq!(twin.card("abc12"), detailed());

    let out = twin.ok(&[&args[..], &["--yes"]].concat());
    assert_eq!(out["cover"], false);
    assert_details_kept(&twin.card("abc12"), &expected);

    let twin = Twin::start();
    twin.seed(detailed());
    let edit = ["content", "edit", "abc12", "--remove-cover"];
    let out = twin.ok(&[&edit[..], &["--yes"]].concat());
    assert_eq!(out["changed"], true);
    assert_eq!(twin.card("abc12"), saved(&expected));
    // There is nothing left to remove, so nothing needs confirming.
    assert_eq!(twin.ok(&edit)["changed"], false);
}

#[test]
fn remove_cover_needs_a_playlist_to_replace_and_no_other_cover_choice() {
    let (twin, dir) = replacing();
    for extra in [
        &["--yes"][..],
        &["--replace", "abc12", "--no-cover", "--yes"],
        &["--replace", "abc12", "--cover", "c.png", "--yes"],
    ] {
        let args = [&["upload", &dir, "--remove-cover"][..], extra].concat();
        assert_eq!(twin.fails(&args), "usage", "{extra:?}");
    }
    assert_eq!(twin.card("abc12"), detailed());
}

#[test]
fn a_detail_changed_elsewhere_during_a_replace_is_kept() {
    let (twin, dir) = replacing();
    twin.state().describe_during_upload = Some(("abc12".into(), "Elders".into()));

    twin.ok(&["upload", &dir, "--replace", "abc12", "--yes"]);

    let mut expected = detailed();
    expected["metadata"]["description"] = json!("Elders");
    assert_details_kept(&twin.card("abc12"), &expected);
}

#[test]
fn nothing_is_written_when_the_playlist_cannot_be_read() {
    // Refused before the upload, and again when read back before saving.
    for (reads, uploaded) in [(0, 0), (1, 2)] {
        let (twin, dir) = replacing();
        twin.state().reads_allowed = Some(reads);

        twin.fails(&["upload", &dir, "--replace", "abc12", "--yes"]);

        assert_eq!(twin.uploaded_audio(), uploaded, "reads allowed: {reads}");
        assert_eq!(twin.card("abc12"), detailed(), "reads allowed: {reads}");
    }
}

#[test]
fn an_age_conflicting_with_the_kept_one_stops_the_replace_before_uploading() {
    let (twin, dir) = replacing();

    assert_eq!(
        twin.fails(&[
            "upload",
            &dir,
            "--replace",
            "abc12",
            "--min-age",
            "9",
            "--yes"
        ]),
        "invalid_input"
    );

    assert_eq!(twin.uploaded_audio(), 0);
    assert_eq!(twin.card("abc12"), detailed());
}

#[test]
fn replacing_with_fewer_chapters_trims_the_shuffle_groups() {
    let (twin, dir) = replacing();
    let mut card = detailed();
    card["content"]["config"]["shuffle"] = json!([
        {"start": 1, "end": 3, "limit": 3},
        {"start": 2, "end": 3, "limit": 2},
    ]);
    twin.state().cards[0] = card;

    twin.ok(&["upload", &dir, "--replace", "abc12", "--yes"]);

    assert_eq!(
        twin.card("abc12")["content"]["config"]["shuffle"],
        json!([{"start": 1, "end": 1, "limit": 1}])
    );
}

#[test]
fn the_replace_dry_run_says_what_stays_and_what_goes() {
    let (twin, dir) = replacing();

    let text = twin.text(&[
        "upload",
        &dir,
        "--replace",
        "abc12",
        "--description",
        "",
        "--dry-run",
    ]);

    assert!(
        text.contains("Details and a cover not given or removed here stay as they are."),
        "{text}"
    );
    assert!(text.contains("Removes: description"), "{text}");
    assert_eq!(twin.card("abc12"), detailed());
}
