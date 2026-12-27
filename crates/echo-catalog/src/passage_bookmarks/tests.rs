use super::*;
use crate::{open_catalog, open_catalog_read_only};

fn original(tx: &Transaction<'_>, id: &str, digest: &str, path: &str) -> Result<(), CatalogError> {
    tx.execute(
        "INSERT INTO assets(id, content_hash, path, size_bytes, duration_millis, imported_at_millis)
         VALUES (?1, ?2, ?3, 100, 9000, 1)",
        params![id, digest, path],
    )?;
    Ok(())
}

#[test]
fn queues_reopen_in_user_order_and_deletions_keep_their_scope() {
    let root = std::env::temp_dir().join(format!("echo-passage-{}", uuid::Uuid::now_v7()));
    let db = root.join("library.sqlite");
    let catalog = open_catalog(&db).unwrap();
    let (queue, second_queue, first, second) = catalog
        .with_transaction(|tx| {
            initialize_passage_bookmarks(tx)?;
            original(tx, "speaker-a", "a", "/Speaker A.wav")?;
            original(tx, "speaker-b", "b", "/Speaker B.wav")?;
            let queue = save_passage_queue(tx, None, "Meeting decisions")?;
            let second_queue = save_passage_queue(tx, None, "Read later")?;
            let first =
                save_passage_bookmark(tx, "speaker-a", "a", "First", (1100, 2100), Some(queue))?;
            let second =
                save_passage_bookmark(tx, "speaker-b", "b", "Second", (220, 9000), Some(queue))?;
            append_passage_to_queue(tx, queue, first)?;
            append_passage_to_queue(tx, second_queue, second)?;
            move_passage_in_queue(tx, queue, second, true)?;
            move_passage_in_queue(tx, queue, second, true)?; // Queue boundary.
            save_passage_queue(tx, Some(queue), "Decision reel")?;
            Ok::<_, CatalogError>((queue, second_queue, first, second))
        })
        .unwrap();
    assert!(
        catalog
            .with_transaction(|tx| save_passage_bookmark(
                tx,
                "speaker-b",
                "b",
                "Stale queue",
                (0, 100),
                Some(979),
            ))
            .is_err()
    );
    drop(catalog);
    let attached = open_catalog_read_only(&db).unwrap();
    attached
        .with_transaction(|tx| {
            let rows = list_passage_bookmarks(tx, Some(queue))?;
            assert_eq!(
                rows.iter().map(|row| row.id).collect::<Vec<_>>(),
                [second, first]
            );
            assert_eq!((rows[1].start_millis, rows[1].end_millis), (1100, 2100));
            assert_eq!(rows[1].original_name, "Speaker A.wav");
            assert_eq!(list_passage_queues(tx)?[0].name, "Decision reel");
            assert_eq!(list_passage_bookmarks(tx, None)?.len(), 2);
            Ok::<_, CatalogError>(())
        })
        .unwrap();
    drop(attached);

    let catalog = open_catalog(&db).unwrap();
    catalog
        .with_transaction(|tx| {
            remove_passage_from_queue(tx, queue, first)?;
            assert!(passage_bookmark(tx, first)?.is_some());
            delete_passage_queue(tx, second_queue)?;
            assert!(passage_bookmark(tx, second)?.is_some());
            append_passage_to_queue(tx, queue, first)?;
            delete_passage_bookmark(tx, second)?;
            assert_eq!(list_passage_bookmarks(tx, Some(queue))?[0].id, first);
            assert!(passage_original(tx, "speaker-b")?.is_some());
            assert_eq!(list_passage_queues(tx)?.len(), 1);
            Ok::<_, CatalogError>(())
        })
        .unwrap();
    drop(catalog);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_reimport_matches_content_identity_and_relink_checks_previous_path() {
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE assets (id TEXT PRIMARY KEY, content_hash TEXT UNIQUE, path TEXT,
           path_status TEXT DEFAULT 'present', size_bytes INTEGER, duration_millis INTEGER, imported_at_millis INTEGER);",
    ).unwrap();
    let tx = db.transaction().unwrap();
    initialize_passage_bookmarks(&tx).unwrap();
    original(&tx, "initial-id", "identity", "/take.wav").unwrap();
    assert!(save_passage_bookmark(&tx, "initial-id", "different", "Bad", (0, 100), None).is_err());
    for range in [(-1, 2), (88, 88), (200, 9001)] {
        assert!(save_passage_bookmark(&tx, "initial-id", "identity", "Bad", range, None).is_err());
    }
    let id = save_passage_bookmark(&tx, "initial-id", "identity", "Quote", (1, 20), None).unwrap();
    let prior = passage_original(&tx, "initial-id").unwrap().unwrap();
    relocate_passage_original(&tx, &prior, "/moved.wav").unwrap();
    assert!(relocate_passage_original(&tx, &prior, "/stale.wav").is_err());
    tx.execute("DELETE FROM assets", []).unwrap();
    assert!(
        passage_bookmark(&tx, id)
            .unwrap()
            .unwrap()
            .original
            .is_none()
    );
    original(&tx, "initial-id", "unrelated", "/take.wav").unwrap();
    assert!(
        passage_bookmark(&tx, id)
            .unwrap()
            .unwrap()
            .original
            .is_none()
    );
    original(&tx, "new-id", "identity", "/same-bytes.wav").unwrap();
    let row = passage_bookmark(&tx, id).unwrap().unwrap();
    assert_eq!(row.original_id, "initial-id");
    assert_eq!(row.original.unwrap().id, "new-id");
}

#[test]
fn saved_cursor_survives_reorder_and_cannot_reattach_to_a_removed_member() {
    let root = std::env::temp_dir().join(format!("echo-queue-resume-{}", uuid::Uuid::now_v7()));
    let db = root.join("library.sqlite");
    let catalog = open_catalog(&db).unwrap();
    let (queue, separate, first, duplicate) = catalog
        .with_transaction(|tx| {
            initialize_passage_bookmarks(tx)?;
            original(tx, "original", "hash", "/meeting.wav")?;
            let queue = save_passage_queue(tx, None, "Decisions")?;
            let separate = save_passage_queue(tx, None, "Replay")?;
            let first = save_passage_bookmark(
                tx,
                "original",
                "hash",
                "First note",
                (400, 4200),
                Some(queue),
            )?;
            let duplicate = save_passage_bookmark(
                tx,
                "original",
                "hash",
                "Second note",
                (400, 4200),
                Some(queue),
            )?;
            append_passage_to_queue(tx, queue, duplicate)?;
            append_passage_to_queue(tx, separate, duplicate)?;
            save_passage_queue_resume(tx, queue, duplicate, 3100)?;
            save_passage_queue_resume(tx, separate, duplicate, 2000)?;
            assert!(save_passage_queue_resume(tx, queue, duplicate, 4200).is_err());
            Ok::<_, CatalogError>((queue, separate, first, duplicate))
        })
        .unwrap();
    drop(catalog);

    let catalog = open_catalog(&db).unwrap();
    catalog
        .with_transaction(|tx| {
            move_passage_in_queue(tx, queue, duplicate, true)?;
            let rows = list_passage_bookmarks(tx, Some(queue))?;
            assert_eq!(
                rows.iter().map(|row| row.id).collect::<Vec<_>>(),
                [duplicate, first]
            );
            assert_eq!(
                passage_queue_resume(tx, queue)?,
                Some(PassageQueueResume {
                    bookmark_id: duplicate,
                    source_millis: 3100
                })
            );
            remove_passage_from_queue(tx, queue, first)?;
            assert!(passage_queue_resume(tx, queue)?.is_some());
            remove_passage_from_queue(tx, queue, duplicate)?;
            assert_eq!(passage_queue_resume(tx, queue)?, None);
            assert!(save_passage_queue_resume(tx, queue, duplicate, 3300).is_err());
            assert_eq!(
                passage_queue_resume(tx, separate)?.unwrap().source_millis,
                2000
            );
            delete_passage_bookmark(tx, duplicate)?;
            assert_eq!(passage_queue_resume(tx, separate)?, None);
            append_passage_to_queue(tx, queue, first)?;
            save_passage_queue_resume(tx, queue, first, 850)?;
            clear_passage_queue_resume(tx, queue)?;
            clear_passage_queue_resume(tx, queue)?;
            assert_eq!(passage_queue_resume(tx, queue)?, None);
            save_passage_queue_resume(tx, queue, first, 850)?;
            delete_passage_queue(tx, queue)?;
            assert_eq!(passage_queue_resume(tx, queue)?, None);
            Ok::<_, CatalogError>(())
        })
        .unwrap();
    drop(catalog);
    std::fs::remove_dir_all(root).unwrap();
}
