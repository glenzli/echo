use std::path::Path;

use echo_domain::ContentHash;

use super::*;
use crate::{
    AssetRegistrationInput, RegisterAsset, SemanticSource, index_semantic_source_text,
    index_transcript, open_catalog, register_asset,
};

fn fixture(
    tx: &Transaction<'_>,
    byte: u8,
    text: &str,
    description: &str,
) -> Result<String, CatalogError> {
    let file = format!("/fixture/meeting_{byte}.wav");
    let id = match register_asset(
        tx,
        &AssetRegistrationInput {
            content_hash: ContentHash::new([byte; 32]),
            path: Path::new(&file),
            size_bytes: 100,
            codec: Some("pcm"),
            duration_millis: Some(3600_000),
            recorded_at_millis: None,
            imported_at_millis: i64::from(byte),
        },
    )? {
        RegisterAsset::Created(asset) | RegisterAsset::Existed(asset) => asset.id,
    };
    index_transcript(tx, &id.to_string(), text)?;
    if !description.is_empty() {
        index_semantic_source_text(
            tx,
            &SemanticSource {
                asset_id: id,
                revision: "test".into(),
                text: description.into(),
            },
        )?;
    }
    Ok(id.to_string())
}

#[test]
fn fuzzy_recall_preserves_literal_precedence_and_stays_inside_scope() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    catalog
        .with_transaction(|tx| -> Result<(), CatalogError> {
            let english = fixture(
                tx,
                1,
                "Pricing came first; Atlas contract renewal came later.",
                "",
            )?;
            let exact = fixture(tx, 2, "We discussed Atlas renewal pricing on Tuesday.", "")?;
            let chinese = fixture(tx, 3, "明年的预算已确认，新合同的续签要另议。", "")?;
            let description = fixture(tx, 4, "", "建议推迟发布，先解决回滚风险")?;
            fixture(
                tx,
                5,
                "Atlas is a display cabinet. We discussed weekly scheduling.",
                "",
            )?;
            fixture(tx, 6, "经费已经确认，下周讨论宣传稿。", "")?;
            let mixed = fixture(tx, 7, "我们讨论 SDK预算，也确认了测试范围。", "")?;

            let phrase = SearchQuery::new("Atlas renewal pricing");
            let hits = search_library_text(tx, &phrase, None, 100)?;
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[0].asset_id, exact);
            assert_eq!(hits[0].quality, MatchQuality::Phrase);
            assert_eq!(hits[1].asset_id, english);
            assert_eq!(hits[1].quality, MatchQuality::Words);
            let hits = search_library_text(tx, &phrase, Some(&[english.clone()]), 1)?;
            assert_eq!(hits[0].asset_id, english);

            let hits = search_library_text(tx, &SearchQuery::new("find Atlas renwal"), None, 10)?;
            assert_eq!(hits.len(), 2);
            assert!(hits.iter().all(|hit| hit.quality == MatchQuality::Related));

            let hits = search_library_text(
                tx,
                &SearchQuery::new("哪次会议讨论了预算和续约？"),
                None,
                10,
            )?;
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].asset_id, chinese);
            assert_eq!(hits[0].snippet, "明年的预算已确认，新合同的续签要另议。");

            let hits =
                search_library_text(tx, &SearchQuery::new("聊到把上线往后挪的会议"), None, 10)?;
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].asset_id, description);
            assert_eq!(hits[0].evidence, SearchEvidence::Description);
            let hits = search_library_text(tx, &SearchQuery::new("SDK 预算"), None, 10)?;
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].asset_id, mixed);
            assert!(
                search_library_text(tx, &SearchQuery::new("\" OR *"), Some(&[]), 10)?.is_empty()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn memory_lookup_limits_index_results_inside_memory_membership() {
    let catalog = open_catalog(Path::new(":memory:")).unwrap();
    catalog
        .with_transaction(|tx| -> Result<(), CatalogError> {
            let material = fixture(tx, 1, "Atlas Atlas Atlas", "")?;
            let memory = fixture(tx, 2, "We discussed Atlas today.", "")?;
            let legacy = fixture(tx, 3, "The Atlas report is ready.", "")?;
            crate::set_sound_membership(tx, &material, false, true, "voice")?;
            tx.execute("DELETE FROM sound_items WHERE asset_id = ?1", [&legacy])?;

            let query = SearchQuery::new("Atlas");
            let eligible = [memory, legacy];
            let explicit = search_library_text(tx, &query, Some(&eligible), 2)?;
            let indexed = search_memory_text(tx, &query, 2)?;
            assert_eq!(indexed.len(), 2);
            for (index_hit, explicit_hit) in indexed.iter().zip(&explicit) {
                assert_eq!(index_hit.asset_id, explicit_hit.asset_id);
                assert_eq!(index_hit.path, explicit_hit.path);
                assert_eq!(index_hit.quality, explicit_hit.quality);
                assert_ne!(index_hit.asset_id, material);
            }
            Ok(())
        })
        .unwrap();
}
