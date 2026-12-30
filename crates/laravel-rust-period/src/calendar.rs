use super::*;
use crate::point::local;
use jiff::{
    SignedDuration,
    civil::{Date, ISOWeekDate, Time, Weekday},
};

/// Calendar fields plus elapsed microseconds, applied in that order.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration {
    /// Whole years.
    pub years: i32,
    /// Whole months, with overflow into the following month.
    pub months: i32,
    /// Local days.
    pub days: i32,
    /// Elapsed time after calendar arithmetic.
    pub micros: i64,
}
fn date(y: i32, m: i32, d: i32) -> Result<Date> {
    let index = i64::from(y) * 12 + i64::from(m) - 1;
    let y = i16::try_from(index.div_euclid(12)).map_err(|_| Error::Limit)?;
    Date::new(y, index.rem_euclid(12) as i8 + 1, 1)
        .and_then(|v| v.checked_add(SignedDuration::from_secs((i64::from(d) - 1) * 86400)))
        .map_err(|_| Error::Limit)
}
fn monday(y: i32, w: i32) -> Result<Date> {
    ISOWeekDate::new(i16::try_from(y).map_err(|_| Error::Limit)?, 1, Weekday::Monday)
        .and_then(|v| {
            v.date()
                .checked_add(SignedDuration::from_secs((i64::from(w) - 1) * 604800))
        })
        .map_err(|_| Error::Limit)
}
fn midnight(d: Date, z: Tz) -> Result<DatePoint> {
    local(d.to_datetime(Time::MIN), z)
}
impl Duration {
    /// Combine signed seconds and a positive microsecond fraction.
    pub fn from_seconds(s: i64, us: u32) -> Result<Self> {
        if us >= 1_000_000 {
            return Err(Error::Limit);
        }
        let micros = s
            .checked_mul(1_000_000)
            .and_then(|n| n.checked_add(if s < 0 { -i64::from(us) } else { i64::from(us) }))
            .ok_or(Error::Limit)?;
        Ok(Self {
            micros,
            ..Self::default()
        })
    }
    fn apply(self, t: DatePoint, k: i32) -> Result<DatePoint> {
        let mut v = t;
        if self.years != 0 || self.months != 0 || self.days != 0 {
            let add = |a: i32, b: i32| {
                b.checked_mul(k)
                    .and_then(|n| a.checked_add(n))
                    .ok_or(Error::Limit)
            };
            let wall = t.wall()?;
            let d = date(
                add(i32::from(wall.year()), self.years)?,
                add(wall.month() as i32, self.months)?,
                add(wall.day() as i32, self.days)?,
            )?;
            v = local(d.to_datetime(wall.time()), t.timezone())?;
        }
        let delta = self.micros.checked_mul(i64::from(k)).ok_or(Error::Limit)?;
        v.shift(delta)
    }
    /// Apply calendar fields before elapsed clock time.
    pub fn add_to(self, t: DatePoint) -> Result<DatePoint> {
        self.apply(t, 1)
    }
    /// Normalize the interval relative to one date.
    pub fn adjusted_to(self, t: DatePoint) -> Result<Self> {
        between(t, self.add_to(t)?)
    }
}
fn between(t: DatePoint, e: DatePoint) -> Result<Duration> {
    let e = DatePoint { zone: t.zone, ..e };
    let ew = e.wall()?;
    let tw = t.wall()?;
    let k = if t <= e { 1 } else { -1 };
    let past = |v: DatePoint| if k == 1 { v > e } else { v < e };
    let mut m =
        (i32::from(ew.year()) - i32::from(tw.year())) * 12 + i32::from(ew.month()) - i32::from(tw.month());
    let mut d = Duration::default();
    loop {
        d.years = m / 12;
        d.months = m % 12;
        if m == 0 || d.add_to(t).is_ok_and(|v| !past(v)) {
            break;
        }
        m -= k;
    }
    d.days = (d.add_to(t)?.wall()?.date().duration_until(ew.date()).as_secs() / 86400) as i32;
    if past(d.add_to(t)?) {
        d.days -= k
    }
    d.micros = e.instant.as_microsecond() - d.add_to(t)?.instant.as_microsecond();
    Ok(d)
}
/// Local calendar boundaries supported by DatePoint and Period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Local Second boundary.
    Second,
    /// Local Minute boundary.
    Minute,
    /// Local Hour boundary.
    Hour,
    /// Local Day boundary.
    Day,
    /// Local IsoWeek boundary.
    IsoWeek,
    /// Local Month boundary.
    Month,
    /// Local Quarter boundary.
    Quarter,
    /// Local Semester boundary.
    Semester,
    /// Local Year boundary.
    Year,
    /// Local IsoYear boundary.
    IsoYear,
}
/// League DatePoint methods for timezone-aware Jiff instants.
pub trait DatePointExt {
    /// Find the local calendar period for this instant.
    fn unit(self, u: Unit, b: Bounds) -> Result<Period>;
    /// Equivalent to `DatePoint::isBefore`.
    fn is_before(&self, p: Period) -> bool;
    /// Equivalent to `DatePoint::isAfter`.
    fn is_after(&self, p: Period) -> bool;
    /// Equivalent to `DatePoint::isDuring`.
    fn is_during(&self, p: Period) -> bool;
    /// Equivalent to `DatePoint::isStarting`.
    fn is_starting(&self, p: Period) -> bool;
    /// Equivalent to `DatePoint::isEnding`.
    fn is_ending(&self, p: Period) -> bool;
    /// Equivalent to `DatePoint::bordersOnStart`.
    fn borders_on_start(&self, p: Period) -> bool;
    /// Equivalent to `DatePoint::bordersOnEnd`.
    fn borders_on_end(&self, p: Period) -> bool;
    /// Test whether two endpoints touch without sharing an included instant.
    fn abuts(&self, p: Period) -> bool;
}
impl DatePointExt for DatePoint {
    /// Equivalent to `DatePoint::isBefore`.
    fn is_before(&self, p: Period) -> bool {
        *self < p.start || self.borders_on_start(p)
    }
    /// Equivalent to `DatePoint::isAfter`.
    fn is_after(&self, p: Period) -> bool {
        *self > p.end || self.borders_on_end(p)
    }
    /// Equivalent to `DatePoint::isDuring`.
    fn is_during(&self, p: Period) -> bool {
        p.contains_point(*self)
    }
    /// Equivalent to `DatePoint::isStarting`.
    fn is_starting(&self, p: Period) -> bool {
        *self == p.start && p.b.is_start_included()
    }
    /// Equivalent to `DatePoint::isEnding`.
    fn is_ending(&self, p: Period) -> bool {
        *self == p.end && p.b.is_end_included()
    }
    /// Equivalent to `DatePoint::bordersOnStart`.
    fn borders_on_start(&self, p: Period) -> bool {
        *self == p.start && !p.b.is_start_included()
    }
    /// Equivalent to `DatePoint::bordersOnEnd`.
    fn borders_on_end(&self, p: Period) -> bool {
        *self == p.end && !p.b.is_end_included()
    }
    /// Test whether two endpoints touch without sharing an included instant.
    fn abuts(&self, p: Period) -> bool {
        self.borders_on_start(p) || self.borders_on_end(p)
    }
    /// Find the local calendar period for this instant.
    fn unit(self, u: Unit, b: Bounds) -> Result<Period> {
        let t = self.wall()?;
        let y = i32::from(t.year());
        let m = t.month() as i32;
        let z = self.zone;
        let w = t.iso_week_date();
        match u {
            Unit::Second | Unit::Minute | Unit::Hour => {
                let step = match u {
                    Unit::Second => 1,
                    Unit::Minute => 60,
                    _ => 3600,
                } * 1_000_000i64;
                let sub = (i64::from(t.hour()) * 3600 + i64::from(t.minute()) * 60 + i64::from(t.second()))
                    * 1_000_000
                    + i64::from(t.subsec_nanosecond() / 1000);
                let start = self.shift(-(sub % step))?;
                Period::after(
                    start,
                    Duration {
                        micros: step,
                        ..Default::default()
                    },
                    b,
                )
            }
            Unit::Day => Period::from_day(y, m, t.day() as i32, z, b),
            Unit::IsoWeek => Period::from_iso_week(i32::from(w.year()), w.week() as i32, z, b),
            Unit::Month => Period::from_month(y, m, z, b),
            Unit::Quarter => Period::from_quarter(y, m / 3 + 1, z, b),
            Unit::Semester => Period::from_semester(y, m / 6 + 1, z, b),
            Unit::Year => Period::from_year(y, z, b),
            Unit::IsoYear => Period::from_iso_year(i32::from(w.year()), z, b),
        }
    }
}
impl Period {
    /// Add a duration to a fixed start.
    pub fn after(s: DatePoint, d: Duration, b: Bounds) -> Result<Self> {
        Self::from_date(s, d.add_to(s)?, b)
    }
    /// Subtract a duration from a fixed end.
    pub fn before(e: DatePoint, d: Duration, b: Bounds) -> Result<Self> {
        Self::from_date(d.apply(e, -1)?, e, b)
    }
    /// Move both ways from the same midpoint.
    pub fn around(t: DatePoint, d: Duration, b: Bounds) -> Result<Self> {
        Self::from_date(d.apply(t, -1)?, d.add_to(t)?, b)
    }
    /// Equivalent to `Period::fromDay`.
    pub fn from_day(y: i32, m: i32, d: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::after(
            midnight(date(y, m, d)?, z)?,
            Duration {
                days: 1,
                ..Default::default()
            },
            b,
        )
    }
    /// Equivalent to `Period::fromIsoWeek`.
    pub fn from_iso_week(y: i32, w: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::after(
            midnight(monday(y, w)?, z)?,
            Duration {
                days: 7,
                ..Default::default()
            },
            b,
        )
    }
    /// Equivalent to `Period::fromIsoYear`.
    pub fn from_iso_year(y: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::from_date(
            midnight(monday(y, 1)?, z)?,
            midnight(monday(y.checked_add(1).ok_or(Error::Limit)?, 1)?, z)?,
            b,
        )
    }
    fn months(y: i32, i: i32, width: i32, z: Tz, b: Bounds) -> Result<Self> {
        let m = i
            .checked_mul(width)
            .and_then(|v| v.checked_sub(width - 1))
            .ok_or(Error::Limit)?;
        let end = m.checked_add(width).ok_or(Error::Limit)?;
        Self::from_date(midnight(date(y, m, 1)?, z)?, midnight(date(y, end, 1)?, z)?, b)
    }
    /// Equivalent to `Period::fromYear`.
    pub fn from_year(y: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::months(y, 1, 12, z, b)
    }
    /// Equivalent to `Period::fromSemester`.
    pub fn from_semester(y: i32, i: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::months(y, i, 6, z, b)
    }
    /// Equivalent to `Period::fromQuarter`.
    pub fn from_quarter(y: i32, i: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::months(y, i, 3, z, b)
    }
    /// Equivalent to `Period::fromMonth`.
    pub fn from_month(y: i32, m: i32, z: Tz, b: Bounds) -> Result<Self> {
        Self::months(y, m, 1, z, b)
    }
    /// Resolve calendar months and days before the remaining elapsed time.
    pub fn date_interval(self) -> Result<Duration> {
        between(self.start, self.end)
    }
    /// Compare calendar durations using the receiver’s start date.
    pub fn date_interval_diff(self, q: Self) -> Result<Duration> {
        between(self.end, q.date_interval()?.add_to(self.start)?)
    }
    /// Compare durations at this start, preserving calendar units.
    pub fn duration_compare(self, d: Duration) -> Result<std::cmp::Ordering> {
        // PHP adds a DateTime::diff interval in local wall time.
        let mut actual = self.end;
        if self.time_duration() < 86400 && self.start.timezone() == self.end.timezone() {
            let delta = self.start.offset()? - self.end.offset()?;
            if delta > 0 {
                actual = actual.shift(i64::from(delta) * 1_000_000)?;
            }
        }
        Ok(actual.cmp(&d.add_to(self.start)?))
    }
    /// Equivalent to `Period::moveStartDate`.
    pub fn move_start_date(self, d: Duration) -> Result<Self> {
        self.starting_on(d.add_to(self.start)?)
    }
    /// Equivalent to `Period::moveEndDate`.
    pub fn move_end_date(self, d: Duration) -> Result<Self> {
        self.ending_on(d.add_to(self.end)?)
    }
    /// Shift both endpoints independently.
    pub fn moved(self, d: Duration) -> Result<Self> {
        Self::from_date(d.add_to(self.start)?, d.add_to(self.end)?, self.b)
    }
    /// Subtract the duration from the start and add it to the end.
    pub fn expand(self, d: Duration) -> Result<Self> {
        Self::from_date(d.apply(self.start, -1)?, d.add_to(self.end)?, self.b)
    }
    /// Equivalent to `Period::withDurationAfterStart`.
    pub fn with_duration_after_start(self, d: Duration) -> Result<Self> {
        Self::after(self.start, d, self.b)
    }
    /// Equivalent to `Period::withDurationBeforeEnd`.
    pub fn with_duration_before_end(self, d: Duration) -> Result<Self> {
        Self::before(self.end, d, self.b)
    }
    /// Round endpoints outward to calendar boundaries in their own zones.
    pub fn snap_to(self, u: Unit) -> Result<Self> {
        let a = self.start.unit(u, self.b)?;
        let b = self.end.unit(u, self.b)?;
        let aligned = if u == Unit::IsoYear {
            self.end.wall()?.year() + 1 == b.end.wall()?.iso_week_date().year()
                && self.end.wall()?.time() == Time::MIN
        } else {
            self.end == b.start
        };
        Self::from_date(a.start, if aligned { self.end } else { b.end }, self.b)
    }
    fn walk(self, d: Duration, k: i32) -> impl Iterator<Item = Result<DatePoint>> {
        let (t, last, first, include) = if k == 1 {
            (
                self.start,
                self.end,
                self.b.is_start_included(),
                self.b.is_end_included(),
            )
        } else {
            (
                self.end,
                self.start,
                self.b.is_end_included(),
                self.b.is_start_included(),
            )
        };
        let mut state = Some(Ok(t));
        std::iter::from_fn(move || {
            let t = match state.take()? {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            if (if k == 1 { t > last } else { t < last }) || t == last && !include {
                return None;
            }
            if t != last {
                state = Some(advance(t, d, k))
            }
            Some(Ok(t))
        })
        .enumerate()
        .filter_map(move |(i, v)| (i > 0 || first || v.is_err()).then_some(v))
    }
    /// Yield dates lazily from the start, honoring both endpoint flags.
    pub fn range_forward(self, d: Duration) -> impl Iterator<Item = Result<DatePoint>> {
        self.walk(d, 1)
    }
    /// Yield dates lazily from the end, honoring both endpoint flags.
    pub fn range_backwards(self, d: Duration) -> impl Iterator<Item = Result<DatePoint>> {
        self.walk(d, -1)
    }
    /// Start each piece at a forward range point and clip the last piece.
    pub fn split_forward(self, d: Duration) -> impl Iterator<Item = Result<Self>> {
        let mut it = self.range_forward(d);
        let mut done = false;
        std::iter::from_fn(move || {
            if done {
                return None;
            }
            let v = it
                .next()?
                .and_then(|s| Self::from_date(s, advance(s, d, 1)?.min(self.end), self.b));
            done = v.is_err();
            Some(v)
        })
    }
    /// Work back from the end and clip the first piece.
    pub fn split_backwards(self, d: Duration) -> impl Iterator<Item = Result<Self>> {
        let mut next = Some(self.end);
        std::iter::from_fn(move || {
            let e = next.take()?;
            Some(advance(e, d, -1).and_then(|s| {
                let s = s.max(self.start);
                if s > self.start {
                    next = Some(s)
                }
                Self::from_date(s, e, self.b)
            }))
        })
    }
}
fn advance(t: DatePoint, d: Duration, k: i32) -> Result<DatePoint> {
    let v = d.apply(t, k)?;
    if (k == 1 && v <= t) || (k == -1 && v >= t) {
        return Err(Error::Step);
    }
    Ok(v)
}

impl Period {
    /// Adapt an inclusive Jiff date range. Use bounded_by to replace its bounds.
    pub fn from_range(range: std::ops::RangeInclusive<DatePoint>) -> Result<Self> {
        let (start, end) = range.into_inner();
        Self::from_date(start, end, Bounds::IncludeAll)
    }
    /// Adapt a half-open date range with explicit PHP bounds.
    pub fn from_date_range(range: std::ops::Range<DatePoint>, bounds: Bounds) -> Result<Self> {
        Self::from_date(range.start, range.end, bounds)
    }
    /// Period::dateRangeForward always excludes the end.
    pub fn date_range_forward(
        self,
        d: Duration,
        include_start: bool,
    ) -> impl Iterator<Item = Result<DatePoint>> {
        self.bounded_by(Bounds::new(include_start, false))
            .range_forward(d)
    }
    /// Period::dateRangeBackwards always excludes the start.
    pub fn date_range_backwards(
        self,
        d: Duration,
        include_end: bool,
    ) -> impl Iterator<Item = Result<DatePoint>> {
        self.bounded_by(Bounds::new(false, include_end))
            .range_backwards(d)
    }
}
