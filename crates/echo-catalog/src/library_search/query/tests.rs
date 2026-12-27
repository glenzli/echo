use super::*;

#[test]
fn meeting_questions_keep_discriminative_terms_in_both_languages() {
    assert_eq!(
        SearchQuery::new("哪次会议讨论了明年预算和续约价格？").terms,
        ["明年", "预算", "续约", "价格"]
    );
    assert_eq!(
        SearchQuery::new("Find the meeting about Ａｔｌａｓ and renwal!").terms,
        ["atlas", "renwal"]
    );
    assert!(SearchQuery::new("!?*").is_empty());
}

#[test]
fn passage_matches_consider_words_and_coverage_instead_of_shared_characters() {
    let query = SearchQuery::new("Atlas renewal pricing");
    let exact = query.passage_score("We debated Atlas renewal pricing near the end.");
    let reordered = query.passage_score("Pricing for renewal of the Atlas license.");
    let related = query.passage_score("For Atlas we discussed the renewals.");
    assert!(exact > reordered && reordered > related && related > 0);
    assert_eq!(
        query.passage_score("A natural river runs inland around a peak"),
        0
    );
    assert_eq!(query.passage_score("We saw Atlas."), 0);
    assert!(SearchQuery::new("上线往后挪").passage_score("下一次发布可能得推迟") > 0);
    assert_eq!(
        SearchQuery::new("续约").passage_score("连续提议约对方见面"),
        0
    );
    assert_eq!(SearchQuery::new("Atlas").passage_score("atlases"), 6); // prefix, never a phrase
}

#[test]
fn typo_support_counts_only_one_edit_or_adjacent_switch() {
    for candidate in ["renewal", "renwil", "renwa", "renawl"] {
        assert!(one_edit_away("renwal", candidate), "{candidate}");
    }
    for candidate in ["renwal", "restart", "rénewal", "re"] {
        assert!(!one_edit_away("renwal", candidate), "{candidate}");
    }
}
