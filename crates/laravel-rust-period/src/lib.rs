//! Rust port of league/period: calendar intervals, booking conflicts and text timelines for Laravel.
//!
//! Upstream: <https://github.com/thephpleague/period>
//!
//! ```
//! assert_eq!(laravel_rust_period::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_period::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}

mod calendar;
mod chart;
mod parse;
mod sequence;
pub use calendar::*;
pub use chart::*;
mod point;
pub use parse::*;
pub use point::{DatePoint, Tz};
pub use sequence::*;
use serde::ser::{Serialize, SerializeStruct, Serializer};

/// Reasons an interval operation can fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Reversed endpoints.
    #[error("use ordered endpoints")]
    Interval,
    /// No shared time.
    #[error("intervals must overlap")]
    Overlap,
    /// No separating gap.
    #[error("intervals must be disjoint")]
    Gap,
    /// Invalid step.
    #[error("choose a step that advances the range")]
    Step,
    /// Unsupported date or excessive work.
    #[error("interval operation exceeds limits")]
    Limit,
    /// Malformed text.
    #[error("invalid interval format")]
    Format,
    /// Invalid sequence offset.
    #[error("period index outside sequence")]
    Index,
}
/// Period operation result.
pub type Result<T> = std::result::Result<T, Error>;
/// Which of the two endpoints belong to a period.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Bounds {
    /// Half-open, as used for bookings.
    #[default]
    IncludeStartExcludeEnd,
    /// Closed.
    IncludeAll,
    /// Open at the start.
    ExcludeStartIncludeEnd,
    /// Open.
    ExcludeAll,
}
impl Bounds {
    /// Select which endpoints are included.
    pub fn new(start: bool, end: bool) -> Self {
        match (start, end) {
            (true, false) => Self::IncludeStartExcludeEnd,
            (true, true) => Self::IncludeAll,
            (false, true) => Self::ExcludeStartIncludeEnd,
            (false, false) => Self::ExcludeAll,
        }
    }
    /// Equivalent to `Bounds::isStartIncluded`.
    pub fn is_start_included(self) -> bool {
        matches!(self, Self::IncludeAll | Self::IncludeStartExcludeEnd)
    }
    /// Equivalent to `Bounds::isEndIncluded`.
    pub fn is_end_included(self) -> bool {
        matches!(self, Self::IncludeAll | Self::ExcludeStartIncludeEnd)
    }
    /// Equivalent to `Bounds::includeStart`.
    pub fn include_start(self) -> Self {
        Self::new(true, self.is_end_included())
    }
    /// Equivalent to `Bounds::includeEnd`.
    pub fn include_end(self) -> Self {
        Self::new(self.is_start_included(), true)
    }
    /// Equivalent to `Bounds::excludeStart`.
    pub fn exclude_start(self) -> Self {
        Self::new(false, self.is_end_included())
    }
    /// Equivalent to `Bounds::excludeEnd`.
    pub fn exclude_end(self) -> Self {
        Self::new(self.is_start_included(), false)
    }
    /// Equivalent to `Bounds::equalsStart`.
    pub fn equals_start(self, b: Self) -> bool {
        self.is_start_included() == b.is_start_included()
    }
    /// Equivalent to `Bounds::equalsEnd`.
    pub fn equals_end(self, b: Self) -> bool {
        self.is_end_included() == b.is_end_included()
    }
    /// Equivalent to `Bounds::replaceStart`.
    pub fn replace_start(self, b: Self) -> Self {
        Self::new(b.is_start_included(), self.is_end_included())
    }
    /// Equivalent to `Bounds::replaceEnd`.
    pub fn replace_end(self, b: Self) -> Self {
        Self::new(self.is_start_included(), b.is_end_included())
    }
}
/// An ordered pair of microsecond instants with explicit bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Period {
    start: DatePoint,
    end: DatePoint,
    b: Bounds,
}
fn utc(t: DatePoint) -> String {
    t.instant.strftime("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}
impl Serialize for Period {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("Period", 4)?;
        st.serialize_field("startDate", &utc(self.start))?;
        st.serialize_field("endDate", &utc(self.end))?;
        st.serialize_field("startDateIncluded", &self.b.is_start_included())?;
        st.serialize_field("endDateIncluded", &self.b.is_end_included())?;
        st.end()
    }
}
impl Period {
    /// Validate endpoint order and truncate both instants to microseconds.
    pub fn from_date(start: DatePoint, end: DatePoint, b: Bounds) -> Result<Self> {
        if start > end {
            return Err(Error::Interval);
        }
        Ok(Self { start, end, b })
    }
    /// Build a UTC interval from Unix seconds.
    pub fn from_timestamp(s: i64, e: i64, b: Bounds) -> Result<Self> {
        let point = |n| DatePoint::from_timestamp(n, Tz::UTC);
        Self::from_date(point(s)?, point(e)?, b)
    }
    /// Equivalent to `Period::startDate`.
    pub fn start_date(self) -> DatePoint {
        self.start
    }
    /// Equivalent to `Period::endDate`.
    pub fn end_date(self) -> DatePoint {
        self.end
    }
    /// Equivalent to `Period::bounds`.
    pub fn bounds(self) -> Bounds {
        self.b
    }
    /// Equivalent to `Period::startingOn`.
    pub fn starting_on(self, t: DatePoint) -> Result<Self> {
        Self::from_date(t, self.end, self.b)
    }
    /// Equivalent to `Period::endingOn`.
    pub fn ending_on(self, t: DatePoint) -> Result<Self> {
        Self::from_date(self.start, t, self.b)
    }
    /// Equivalent to `Period::boundedBy`.
    pub fn bounded_by(self, b: Bounds) -> Self {
        Self { b, ..self }
    }
    /// Subtract whole Unix timestamps, ignoring fractional seconds.
    pub fn time_duration(self) -> i64 {
        self.end.timestamp() - self.start.timestamp()
    }
    /// Subtract the other interval’s elapsed seconds.
    pub fn time_duration_diff(self, q: Self) -> i64 {
        self.time_duration() - q.time_duration()
    }
    /// Format UTC endpoints with six fractional digits.
    pub fn to_iso8601(self) -> String {
        format!("{}/{}", utc(self.start), utc(self.end))
    }
    /// Equivalent to `Period::isStartedBy`.
    pub fn is_started_by(self, q: Self) -> bool {
        self.start == q.start && self.b.equals_start(q.b)
    }
    /// Equivalent to `Period::isEndedBy`.
    pub fn is_ended_by(self, q: Self) -> bool {
        self.end == q.end && self.b.equals_end(q.b)
    }
    /// Equivalent to `Period::meetsOnStart`.
    pub fn meets_on_start(self, q: Self) -> bool {
        self.end == q.start && self.b.is_end_included() && q.b.is_start_included()
    }
    /// Equivalent to `Period::meetsOnEnd`.
    pub fn meets_on_end(self, q: Self) -> bool {
        q.meets_on_start(self)
    }
    /// Equivalent to `Period::bordersOnStart`.
    pub fn borders_on_start(self, q: Self) -> bool {
        self.end == q.start && !self.meets_on_start(q)
    }
    /// Equivalent to `Period::bordersOnEnd`.
    pub fn borders_on_end(self, q: Self) -> bool {
        q.borders_on_start(self)
    }
    /// Test whether two endpoints touch without sharing an included instant.
    pub fn abuts(self, q: Self) -> bool {
        self.borders_on_start(q) || self.borders_on_end(q)
    }
    /// Test whether the touching endpoints are both included.
    pub fn meets(self, q: Self) -> bool {
        self.meets_on_start(q) || self.meets_on_end(q)
    }
    /// Equivalent to `Period::isBefore`.
    pub fn is_before(self, q: Self) -> bool {
        self.end < q.start || self.borders_on_start(q)
    }
    /// Equivalent to `Period::isAfter`.
    pub fn is_after(self, q: Self) -> bool {
        q.is_before(self)
    }
    /// Test for shared time, including a shared closed endpoint.
    pub fn overlaps(self, q: Self) -> bool {
        self.meets(q) || (!self.abuts(q) && self.start < q.end && self.end > q.start)
    }
    /// Check a single instant against both endpoint flags.
    pub fn contains_point(self, t: DatePoint) -> bool {
        (t > self.start || t == self.start && self.b.is_start_included())
            && (t < self.end || t == self.end && self.b.is_end_included())
    }
    /// Check containment with the endpoint rules of league/period 5.4.
    pub fn contains(self, q: Self) -> bool {
        match (self.start == q.start, self.end == q.end) {
            (true, true) => self.b == q.b || self.b == Bounds::IncludeAll,
            (true, false) => {
                (self.is_started_by(q) || self.b.is_start_included()) && self.contains_point(q.end)
            }
            (false, true) => {
                (self.is_ended_by(q) || self.b.is_end_included()) && self.contains_point(q.start)
            }
            _ => self.start < q.start && self.end > q.end,
        }
    }
    /// Equivalent to `Period::isDuring`.
    pub fn is_during(self, q: Self) -> bool {
        q.contains(self)
    }
    /// Enclose the intervals, including any gap between them.
    pub fn merge(mut self, q: Self) -> Self {
        if q.start < self.start {
            self.start = q.start;
            self.b = self.b.replace_start(q.b)
        }
        if q.end > self.end {
            self.end = q.end;
            self.b = self.b.replace_end(q.b)
        }
        self
    }
    /// Return the shared interval or an error for disjoint inputs.
    pub fn intersect(mut self, q: Self) -> Result<Self> {
        if !self.overlaps(q) {
            return Err(Error::Overlap);
        }
        if q.start > self.start {
            self.start = q.start;
            self.b = self.b.replace_start(q.b)
        }
        if q.end < self.end {
            self.end = q.end;
            self.b = self.b.replace_end(q.b)
        }
        Ok(self)
    }
    /// Return the interval between disjoint inputs.
    pub fn gap(self, q: Self) -> Result<Self> {
        if self.overlaps(q) {
            return Err(Error::Gap);
        }
        if q.start > self.start {
            Self::from_date(
                self.end,
                q.start,
                Bounds::new(!self.b.is_end_included(), !q.b.is_start_included()),
            )
        } else {
            Self::from_date(q.end, self.start, self.b)
        }
    }
    /// Return the parts outside the intersection of overlapping intervals.
    pub fn diff(self, q: Self) -> Result<Sequence> {
        if self == q {
            return Ok(Sequence::default());
        }
        let i = self.intersect(q)?;
        let m = self.merge(q);
        let left = Self {
            start: m.start,
            end: i.start,
            b: Bounds::new(m.b.is_start_included(), !i.b.is_start_included()),
        };
        let right = Self {
            start: i.end,
            end: m.end,
            b: Bounds::new(!i.b.is_end_included(), m.b.is_end_included()),
        };
        Ok(Sequence(if m.start == i.start {
            vec![right]
        } else if m.end == i.end {
            vec![left]
        } else {
            vec![left, right]
        }))
    }
    /// Combine overlapping periods and retain separate disjoint ones.
    pub fn union(self, q: Self) -> Sequence {
        Sequence(vec![self, q]).unions()
    }
    /// Remove each supplied interval in order, preserving the remaining pieces.
    pub fn subtract(self, others: &[Self]) -> Result<Sequence> {
        Sequence(vec![self]).subtract(others)
    }
}

/// Reject a booking that overlaps an existing period in Laravel validation.
#[cfg(feature = "laravel")]
#[derive(Debug, Clone)]
pub struct Available(pub Sequence);

#[cfg(feature = "laravel")]
impl From<Available> for laravel::validation::Rule {
    fn from(rule: Available) -> Self {
        Self::custom(rule)
    }
}
#[cfg(feature = "laravel")]
impl laravel::validation::ValidationRule for Available {
    async fn validate(
        &self,
        field: &laravel::validation::Field<'_>,
    ) -> std::result::Result<(), laravel::validation::RuleError> {
        let invalid = || field.reject("Enter a non-empty booking interval.");
        let text = field.value.and_then(|v| v.as_str()).ok_or_else(invalid)?;
        let p = Period::from_iso8601("%+", text, Tz::UTC, Bounds::default()).map_err(|_| invalid())?;
        if p.start == p.end {
            return Err(invalid());
        }
        if self.0.0.iter().any(|q| q.overlaps(p)) {
            return Err(field.reject("This time is already booked."));
        }
        Ok(())
    }
}
