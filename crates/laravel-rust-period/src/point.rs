use super::*;
use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use std::cmp::Ordering;

/// An IANA name from the bundled time zone database.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tz(&'static str);
impl Tz {
    /// Coordinated Universal Time.
    pub const UTC: Self = Self("UTC");
    fn zone(self) -> Result<TimeZone> {
        if self == Self::UTC {
            return Ok(TimeZone::UTC);
        }
        TimeZone::get(self.0).map_err(|_| Error::Format)
    }
}
impl std::str::FromStr for Tz {
    type Err = Error;
    fn from_str(name: &str) -> Result<Self> {
        if name.len() > 128 {
            return Err(Error::Format);
        }
        let (name, _) = jiff_tzdb::get(name).ok_or(Error::Format)?;
        Ok(Self(name))
    }
}
/// Jiff timestamp with a named calendar zone. Equality and ordering use the instant.
#[derive(Clone, Copy, Debug)]
pub struct DatePoint {
    pub(crate) instant: Timestamp,
    pub(crate) zone: Tz,
}
impl PartialEq for DatePoint {
    fn eq(&self, q: &Self) -> bool {
        self.instant == q.instant
    }
}
impl Eq for DatePoint {}
impl PartialOrd for DatePoint {
    fn partial_cmp(&self, q: &Self) -> Option<Ordering> {
        Some(self.cmp(q))
    }
}
impl Ord for DatePoint {
    fn cmp(&self, q: &Self) -> Ordering {
        self.instant.cmp(&q.instant)
    }
}
impl std::hash::Hash for DatePoint {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.instant.hash(h)
    }
}
impl DatePoint {
    /// Retain the supplied zone for local calculations and floor to microseconds.
    pub fn from_date(t: Timestamp, zone: Tz) -> Result<Self> {
        let micros = i64::try_from(t.as_nanosecond().div_euclid(1000)).map_err(|_| Error::Limit)?;
        let instant = Timestamp::from_microsecond(micros).map_err(|_| Error::Limit)?;
        if TimeZone::UTC.to_datetime(instant).year() < 1 {
            return Err(Error::Limit);
        }
        Ok(Self { instant, zone })
    }
    /// Construct an instant from Unix seconds.
    pub fn from_timestamp(s: i64, z: Tz) -> Result<Self> {
        Self::from_date(Timestamp::from_second(s).map_err(|_| Error::Limit)?, z)
    }
    /// The underlying Jiff instant, with microsecond precision.
    pub fn instant(self) -> Timestamp {
        self.instant
    }
    /// Whole Unix seconds, rounded toward negative infinity.
    pub fn timestamp(self) -> i64 {
        self.instant.as_microsecond().div_euclid(1_000_000)
    }
    /// Calendar zone used by this point.
    pub fn timezone(self) -> Tz {
        self.zone
    }
    /// Local wall time at this instant.
    pub fn wall(self) -> Result<DateTime> {
        Ok(self.zone.zone()?.to_datetime(self.instant))
    }
    pub(crate) fn offset(self) -> Result<i32> {
        Ok(self.zone.zone()?.to_offset(self.instant).seconds())
    }
    pub(crate) fn shift(self, us: i64) -> Result<Self> {
        let n = self
            .instant
            .as_microsecond()
            .checked_add(us)
            .ok_or(Error::Limit)?;
        Self::from_date(
            Timestamp::from_microsecond(n).map_err(|_| Error::Limit)?,
            self.zone,
        )
    }
    pub(crate) fn format(self, layout: &str) -> Result<String> {
        jiff::fmt::strtime::format(layout, &self.instant.to_zoned_datetime(self.zone.zone()?))
            .map_err(|_| Error::Format)
    }
}
pub(crate) fn local(w: DateTime, z: Tz) -> Result<DatePoint> {
    DatePoint::from_date(z.zone()?.to_timestamp(w).map_err(|_| Error::Limit)?, z)
}
