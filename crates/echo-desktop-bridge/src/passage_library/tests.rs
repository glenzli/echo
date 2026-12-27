use super::*;
use crate::session::open_session;
use rusqlite::params;
use tempfile::tempdir;

fn call(library: &PassageLibrary, request: Value) -> Value {
    serde_json::from_str(&library.passage_library_request(&request.to_string())).unwrap()
}

#[test]
fn preparation_never_substitutes_other_bytes_and_relocation_requires_the_original() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("recording.wav");
    let moved = temp.path().join("same recording.wav");
    fs::write(&path, b"original").unwrap();
    let hash = echo_core::hash_file(&path).unwrap().to_string();
    let database = temp.path().join("library.sqlite");
    let cache = temp.path().join("cache");
    let session = open_session(database.to_str().unwrap(), cache.to_str().unwrap()).unwrap();
    let library = session.session_passage_library();
    session.catalog.with_transaction(|tx| {
        tx.execute(
            "INSERT INTO assets(id, content_hash, path, size_bytes, duration_millis, imported_at_millis)
             VALUES('original', ?1, ?2, 8, 3000, 0)",
            params![hash, path.to_str().unwrap()],
        )?;
        Ok::<_, CatalogError>(())
    }).unwrap();
    let queue = call(&library, json!({"action":"saveQueue", "name":"Decisions"}))["id"]
        .as_i64()
        .unwrap();
    let mut ids = Vec::new();
    for end in [1700, 2000] {
        let saved = call(
            &library,
            json!({
                "action":"saveBookmark", "assetId":"original", "expectedHash":hash, "label":"Quote",
                "startMillis": 1000, "endMillis":end, "queueId":queue,
            }),
        );
        ids.push(saved["id"].as_i64().unwrap());
    }
    let prepare = || {
        call(
            &library,
            json!({"action":"prepare", "selection":{"kind":"queue","id":queue}}),
        )
    };
    let source = || call(&library, json!({"action":"source", "assetId":"original"}));
    assert_eq!(source()["expectedHash"], hash);
    let ready = prepare();
    assert_eq!(ready["bookmarks"][0]["status"], "ready");
    assert_eq!(ready["bookmarks"][1]["status"], "ready");
    let stamp = ready["bookmarks"][1]["playback"]["fileStamp"]
        .as_str()
        .unwrap();
    assert!(passage_file_matches(path.to_str().unwrap(), stamp));
    assert_eq!(ready["bookmarks"][0]["startMillis"], 1000);
    assert_eq!(ready["bookmarks"][0]["endMillis"], 1700);
    assert!(library.passage_queue_checkpoint(queue, ids[1], 1550));
    assert_eq!(
        prepare()["resume"],
        json!({"bookmarkId":ids[1],"sourceMillis":1550})
    );
    assert_eq!(
        call(&library, json!({"action":"list","queueId":queue}))["resume"],
        prepare()["resume"]
    );
    fs::rename(&path, &moved).unwrap();
    assert_eq!(prepare()["bookmarks"][0]["status"], "missing");
    fs::write(&path, b"replaced").unwrap(); // Same length as the original.
    let changed = prepare();
    for row in changed["bookmarks"].as_array().unwrap() {
        assert_eq!(row["status"], "changed");
        assert!(row.get("playback").is_none());
    }
    let relapse = |file: &Path| {
        call(
            &library,
            json!({
                "action":"relocate", "bookmarkId":ids[0], "path":file,
            }),
        )
    };
    assert_eq!(relapse(&path)["error"], "changed");
    assert_eq!(source()["name"], "recording.wav");
    assert_eq!(relapse(&moved), json!({}));
    let recovered = prepare();
    assert_eq!(
        recovered["bookmarks"][1]["playback"]["path"],
        moved.canonicalize().unwrap().to_str().unwrap()
    );
    assert_eq!(fs::read(&moved).unwrap(), b"original");
    assert_eq!(fs::read(&path).unwrap(), b"replaced");
    assert_eq!(recovered["resume"]["sourceMillis"], 1550);
    assert!(library.passage_queue_checkpoint(queue, 0, 0));
    assert_eq!(prepare()["resume"], Value::Null);
}

#[cfg(unix)]
#[test]
fn verification_rejects_same_size_contents_with_the_original_modification_time() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("recording.wav");
    fs::write(&file, b"original").unwrap();
    let hash = echo_core::hash_file(&file).unwrap().to_string();
    let stamp = verified_stamp(&file, &hash).unwrap();
    let token = stamp.token();
    let copy = temp.path().join("other.wav");
    fs::write(&copy, b"replaced").unwrap();
    fs::File::options()
        .write(true)
        .open(&copy)
        .unwrap()
        .set_modified(stamp.modified)
        .unwrap();
    fs::rename(copy, &file).unwrap();
    let replacement = FileStamp::read(&file).unwrap();
    assert_eq!(
        (replacement.bytes, replacement.modified),
        (stamp.bytes, stamp.modified)
    );
    assert!(!passage_file_matches(file.to_str().unwrap(), &token));
}
