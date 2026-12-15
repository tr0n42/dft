//! A queue of things each due at a tick, taken out in the order a stable
//! sort of the whole queue by tick would give: by tick, and in the order
//! they were put in within a tick. Filed by tick, so putting things in costs
//! their own number, not the queue's. (The code review of 14 Dec 2026: two
//! queues, the falling cells and the ground waiting to be thrown, were kept
//! as one list sorted whole after each addition; a big blast's or a salvo's
//! additions each moved the whole queue.)
use std::collections::{BTreeMap, VecDeque};

/// What a `DueQueue` holds: the tick it is due.
pub trait Due {
    fn due(&self) -> u64;
}

pub struct DueQueue<T> {
    by: BTreeMap<u64, VecDeque<T>>,
    n: usize,
}

impl<T> Default for DueQueue<T> {
    fn default() -> Self {
        DueQueue { by: BTreeMap::new(), n: 0 }
    }
}

impl<T: Due> DueQueue<T> {
    pub fn push(&mut self, t: T) {
        self.by.entry(t.due()).or_default().push_back(t);
        self.n += 1;
    }

    pub fn extend(&mut self, ts: impl IntoIterator<Item = T>) {
        for t in ts {
            self.push(t);
        }
    }

    /// The first thing due, if it is due by `tick`.
    pub fn pop_due(&mut self, tick: u64) -> Option<T> {
        let mut e = self.by.first_entry()?;
        if *e.key() > tick {
            return None;
        }
        let t = e.get_mut().pop_front();
        if e.get().is_empty() {
            e.remove();
        }
        if t.is_some() {
            self.n -= 1;
        }
        t
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The tick the last thing is due (the latest).
    pub fn last_due(&self) -> Option<u64> {
        self.by.last_key_value().map(|(k, _)| *k)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.by.values().flat_map(|q| q.iter())
    }

    /// Each thing, to change in place (never its tick).
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.by.values_mut().flat_map(|q| q.iter_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Due for (u64, u32) {
        fn due(&self) -> u64 {
            self.0
        }
    }

    #[test]
    fn comes_out_as_a_stable_sort_would() {
        let mut q = DueQueue::default();
        let mut all = Vec::new();
        let mut k = 0u32;
        for round in 0..50u64 {
            for j in 0..20u64 {
                let t = (round * 7 + j * 13) % 61;
                q.push((t, k));
                all.push((t, k));
                k += 1;
            }
        }
        all.sort_by_key(|e| e.0);
        let mut out = Vec::new();
        while let Some(e) = q.pop_due(u64::MAX) {
            out.push(e);
        }
        assert_eq!(out, all);
        assert!(q.is_empty());
    }
}
