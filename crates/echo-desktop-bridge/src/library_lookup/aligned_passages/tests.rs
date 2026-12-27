use super::*;

fn items(words: &[&str]) -> Vec<AlignmentItem> {
    (0_u32..)
        .zip(words)
        .map(|(index, word)| AlignmentItem {
            start: 1_500.0 + f64::from(index) / 2.0,
            end: 1_500.0 + f64::from(index + 1) / 2.0,
            text: (*word).to_owned(),
        })
        .collect()
}

#[test]
fn word_alignment_finds_a_phrase_inside_one_broad_utterance() {
    let words = items(&[
        "The", "previous", "talk", "ended", "Atlas", "contract", "renewal", "approved",
    ]);
    let hits = search(
        "The previous talk ended. Atlas contract renewal approved.",
        "The previous talk ended Atlas contract renewal approved",
        &words,
        &SearchQuery::new("Atlas renewal"),
        None,
    );
    assert_eq!(
        hits,
        [(1_502_000, "Atlas contract renewal approved.".to_owned())]
    );
    assert!(
        search(
            "different revision",
            "Atlas contract renewal approved",
            &words,
            &SearchQuery::new("Atlas"),
            None
        )
        .is_empty()
    );
}

#[test]
fn chinese_aligner_characters_are_joined_for_contiguous_search() {
    let words = items(&["先", "查", "报", "价", "再", "确", "认", "续", "签"]);
    let hits = search(
        "先查报价，再确认续签。",
        "先查报价再确认续签",
        &words,
        &SearchQuery::new("续约"),
        None,
    );
    assert_eq!(hits, [(1_503_500, "续签。".to_owned())]);
}

#[test]
fn excerpt_keeps_original_punctuation_and_ends_where_term_coverage_is_complete() {
    let words = items(&[
        "先", "确", "认", "经", "费", "合", "同", "照", "旧", "下", "一", "题", "稍", "后", "讨",
        "论",
    ]);
    let hits = search(
        "先确认经费，合同照旧。下一题稍后讨论。",
        "先确认经费合同照旧下一题稍后讨论",
        &words,
        &SearchQuery::new("经费"),
        None,
    );
    assert_eq!(hits, [(1_501_500, "经费，合同照旧。".to_owned())]);
}

#[test]
fn an_exact_quote_seeks_to_the_closest_source_occurrence() {
    let transcript = "Roll back first. Roll back again.";
    let aligned = "Roll back first Roll back again";
    let words = items(&["Roll", "back", "first", "Roll", "back", "again"]);
    assert_eq!(
        quote_start(transcript, aligned, &words, "Roll back", 1_502_500, None),
        Some(1_501_500)
    );
    assert_eq!(
        quote_start(
            transcript,
            aligned,
            &words[1..],
            "Roll back",
            1_502_500,
            None
        ),
        None
    );
}
