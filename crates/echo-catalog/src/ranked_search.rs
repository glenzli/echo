//! Bounded, deterministic top-k selection shared by the two vector indexes.
//!
//! Scoring still visits every eligible vector. Only the best requested results
//! are retained, instead of allocating and sorting the entire catalog.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub(crate) trait SearchRank {
    /// Search order: a smaller value is a better result.
    fn compare_rank(&self, other: &Self) -> Ordering;
}

#[derive(Debug)]
struct Ranked<T>(T);

impl<T: SearchRank> PartialEq for Ranked<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: SearchRank> Eq for Ranked<T> {}

impl<T: SearchRank> PartialOrd for Ranked<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: SearchRank> Ord for Ranked<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.compare_rank(&other.0)
    }
}

#[derive(Debug)]
pub(crate) struct TopResults<T: SearchRank> {
    limit: usize,
    // The heap root is the worst retained result, so replacement is O(log k).
    hits: BinaryHeap<Ranked<T>>,
}

impl<T: SearchRank> TopResults<T> {
    pub(crate) fn new(limit: u64) -> Self {
        Self {
            limit: usize::try_from(limit).unwrap_or(usize::MAX),
            // Do not reserve an untrusted caller's limit; grow with actual hits.
            hits: BinaryHeap::new(),
        }
    }

    pub(crate) fn push(&mut self, hit: T) {
        if self.limit == 0 {
            return;
        }
        if self.hits.len() < self.limit {
            self.hits.push(Ranked(hit));
        } else if let Some(mut worst) = self.hits.peek_mut()
            && hit.compare_rank(&worst.0) == Ordering::Less
        {
            *worst = Ranked(hit);
        }
    }

    pub(crate) fn into_sorted_vec(self) -> Vec<T> {
        self.hits
            .into_sorted_vec()
            .into_iter()
            .map(|entry| entry.0)
            .collect()
    }
}

#[cfg(test)]
mod tests;
