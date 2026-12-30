use super::*;
use std::collections::HashSet;

/// Periods in insertion order. Use the inner vector for native iteration and mutation.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Sequence(pub Vec<Period>);
impl Sequence {
    fn index(&self, i: isize) -> Result<usize> {
        let n = self.0.len();
        let pos = if i < 0 {
            n.checked_sub(i.unsigned_abs())
        } else {
            Some(i as usize)
        };
        pos.filter(|&j| j < n).ok_or(Error::Index)
    }
    /// Read a period by position, counting negative indexes from the end.
    pub fn get(&self, i: isize) -> Result<Period> {
        Ok(self.0[self.index(i)?])
    }
    /// Equivalent to `Sequence::set`.
    pub fn set(&mut self, i: isize, p: Period) -> Result<()> {
        let j = self.index(i)?;
        self.0[j] = p;
        Ok(())
    }
    /// Equivalent to `Sequence::remove`.
    pub fn remove(&mut self, i: isize) -> Result<Period> {
        let j = self.index(i)?;
        Ok(self.0.remove(j))
    }
    /// Equivalent to `Sequence::insert`.
    pub fn insert(&mut self, i: isize, p: Period) -> Result<()> {
        if i == self.0.len() as isize {
            self.0.push(p)
        } else {
            let j = self.index(i)?;
            self.0.insert(j, p)
        }
        Ok(())
    }
    /// Equivalent to `Sequence::indexOf`.
    pub fn index_of(&self, p: Period) -> Option<usize> {
        self.0.iter().position(|v| *v == p)
    }
    /// Check containment with the endpoint rules of league/period 5.4.
    pub fn contains(&self, ps: &[Period]) -> bool {
        !ps.is_empty() && ps.iter().all(|p| self.0.contains(p))
    }
    /// Enclose every item, returning no period for an empty collection.
    pub fn length(&self) -> Option<Period> {
        self.0.iter().copied().reduce(Period::merge)
    }
    /// Equivalent to `Sequence::totalTimeDuration`.
    pub fn total_time_duration(&self) -> i64 {
        self.0.iter().fold(0, |n, p| n.saturating_add(p.time_duration()))
    }
    /// Return a stable sorted copy.
    pub fn sorted(&self) -> Self {
        let mut out = self.clone();
        out.0.sort_by_key(|p| p.start);
        out
    }
    /// Require a nonempty sequence and a match at every position.
    pub fn every(&self, f: impl FnMut(&Period) -> bool) -> bool {
        !self.0.is_empty() && self.0.iter().all(f)
    }
    /// Merge overlapping runs in chronological order.
    pub fn unions(&self) -> Self {
        let mut out = Self::default();
        for p in self.sorted().0 {
            if let Some(q) = out.0.last_mut()
                && q.overlaps(p)
            {
                *q = q.merge(p);
                continue;
            }
            out.0.push(p)
        }
        out
    }
    /// Find the time between successive non-overlapping intervals.
    pub fn gaps(&self) -> Result<Self> {
        let mut out = Self::default();
        let mut it = self.sorted().0.into_iter();
        let Some(mut cur) = it.next() else { return Ok(out) };
        for p in it {
            if !cur.overlaps(p) {
                out.0.push(cur.gap(p)?)
            }
            if !cur.contains(p) {
                cur = p
            }
        }
        Ok(out)
    }
    /// Find common intervals in chronological order.
    pub fn intersections(&self) -> Result<Self> {
        let mut out = Self::default();
        let mut it = self.sorted().0.into_iter();
        let Some(mut cur) = it.next() else { return Ok(out) };
        let mut seen = HashSet::new();
        let mut prev = false;
        for p in it {
            let contained = cur.contains(p);
            if !seen.contains(&cur) && (cur.overlaps(p) || contained && prev) {
                let v = cur.intersect(p)?;
                seen.insert(v);
                out.0.push(v)
            }
            prev = contained;
            if !contained {
                cur = p
            }
        }
        Ok(out)
    }
    /// Remove each supplied interval in order, preserving the remaining pieces.
    pub fn subtract(&self, others: &[Period]) -> Result<Self> {
        let mut budget = 1_000_000usize;
        let mut items = self.0.clone();
        for &p in others {
            budget = budget.checked_sub(items.len() + 1).ok_or(Error::Limit)?;
            let mut out = vec![];
            for q in items {
                if q.overlaps(p) {
                    out.extend(q.diff(p)?.0.into_iter().filter(|v| q.overlaps(*v)))
                } else {
                    out.push(q)
                }
            }
            items = out
        }
        Ok(Self(items))
    }
}
