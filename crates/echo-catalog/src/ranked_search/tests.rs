use std::cmp::Ordering;

use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Hit {
    score: i32,
    id: u32,
}

impl SearchRank for Hit {
    fn compare_rank(&self, other: &Self) -> Ordering {
        other.score.cmp(&self.score).then(self.id.cmp(&other.id))
    }
}

fn fixture(count: u32) -> Vec<Hit> {
    (0..count)
        .map(|id| Hit {
            score: i32::try_from(id.wrapping_mul(2654435761) % 997).expect("bounded"),
            id,
        })
        .collect()
}

#[test]
fn bounded_results_match_full_sort_for_limits_orders_and_score_ties() {
    let source = fixture(1024);
    let mut expected = source.clone();
    expected.sort_by(SearchRank::compare_rank);
    for limit in [0, 1, 2, 40, 1023, 1024, 2048, u64::MAX] {
        for reverse in [false, true] {
            let mut hits = source.clone();
            if reverse {
                hits.reverse();
            }
            let mut top = TopResults::new(limit);
            for hit in hits {
                top.push(hit);
                assert!(top.hits.len() <= usize::try_from(limit).unwrap_or(usize::MAX));
            }
            let count = expected
                .len()
                .min(usize::try_from(limit).unwrap_or(usize::MAX));
            assert_eq!(top.into_sorted_vec(), expected[..count]);
        }
    }
}

#[test]
fn huge_limit_does_not_preallocate_and_empty_input_is_empty() {
    let top = TopResults::<Hit>::new(u64::MAX);
    assert_eq!(top.hits.capacity(), 0);
    assert!(top.into_sorted_vec().is_empty());
}

#[test]
#[ignore = "synthetic ranking benchmark; run explicitly with --ignored --nocapture"]
fn benchmark_full_sort_against_top_40() {
    let source = fixture(100_000);
    let mut full = source.clone();
    let start = std::time::Instant::now();
    full.sort_by(SearchRank::compare_rank);
    full.truncate(40);
    let full_elapsed = start.elapsed();
    let mut top = TopResults::new(40);
    let start = std::time::Instant::now();
    for hit in source {
        top.push(hit);
    }
    assert_eq!(top.hits.len(), 40);
    let retained_capacity = top.hits.capacity();
    assert_eq!(top.into_sorted_vec(), full);
    eprintln!(
        "100000 synthetic hits, k=40: full-sort={full_elapsed:?}, bounded={:?}, retained-capacity={retained_capacity}",
        start.elapsed()
    );
}
