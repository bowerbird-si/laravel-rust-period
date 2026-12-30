use super::*;
use crate::point::local;

use regex::Regex;

use std::sync::LazyLock;

fn number(s: &str) -> Result<i32> {
    s.parse().map_err(|_| Error::Format)
}
fn micros(h: i32, m: i32, s: i32, us: i32) -> Result<i64> {
    let n = i64::from(h) * 3600 + i64::from(m) * 60 + i64::from(s);
    n.checked_mul(1_000_000)
        .and_then(|v| v.checked_add(i64::from(us)))
        .ok_or(Error::Limit)
}
fn fraction(s: &str) -> Result<i32> {
    if s.len() > 6 || !s.bytes().all(|v| v.is_ascii_digit()) {
        return Err(Error::Format);
    }
    number(&format!("{s:0<6}"))
}
macro_rules! pattern {
    ($s:literal) => {{
        static RE: LazyLock<std::result::Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new($s));
        RE.as_ref().map_err(|_| Error::Format)?
    }};
}
impl Duration {
    /// Parse ISO duration components including fractional seconds.
    pub fn from_iso_string(s: &str) -> Result<Self> {
        if s.len() > 256 {
            return Err(Error::Limit);
        }
        let s =
            pattern!(r"^P([0-9]{4})-([0-9]{2})-([0-9]{2})T([0-9]{2}):([0-9]{2}):([0-9]{2})(\.[0-9]{1,6})?$")
                .replace(s, "P${1}Y${2}M${3}DT${4}H${5}M${6}${7}S");
        let v=pattern!(r"^P(?:([0-9]{1,8})Y)?(?:([0-9]{1,8})M)?(?:([0-9]{1,8})W)?(?:([0-9]{1,8})D)?(?:T(?:([0-9]{1,8})H)?(?:([0-9]{1,8})M)?(?:([0-9]{1,8})(?:\.([0-9]{1,6}))?S)?(?:([0-9]{1,6})F)?)?$").captures(&s).ok_or(Error::Format)?;
        if s == "P" || s.ends_with('T') || v.get(8).is_some() && v.get(9).is_some() {
            return Err(Error::Format);
        }
        let n = |i| v.get(i).map_or(Ok(0), |m| number(m.as_str()));
        Ok(Self {
            years: n(1)?,
            months: n(2)?,
            days: n(3)? * 7 + n(4)?,
            micros: micros(
                n(5)?,
                n(6)?,
                n(7)?,
                fraction(v.get(8).map_or("", |v| v.as_str()))? + n(9)?,
            )?,
        })
    }
    /// Parse minutes and seconds with optional hours and fractional seconds.
    pub fn from_chrono_string(s: &str) -> Result<Self> {
        Self::clock(s, true)
    }
    /// Parse hours and minutes with optional seconds and fractional seconds.
    pub fn from_time_string(s: &str) -> Result<Self> {
        Self::clock(s, false)
    }
    fn clock(s: &str, chrono: bool) -> Result<Self> {
        let v = pattern!(r"^([+-]?)([0-9]{1,8}):([0-9]{1,8})(?::([0-9]{1,8}))?(?:\.([0-9]{1,6}))?$")
            .captures(s)
            .ok_or(Error::Format)?;
        let (mut h, mut m, mut sec) = (number(&v[2])?, number(&v[3])?, 0);
        if let Some(t) = v.get(4) {
            sec = number(t.as_str())?
        } else if chrono {
            sec = m;
            m = h;
            h = 0
        } else if v.get(5).is_some() {
            return Err(Error::Format);
        }
        let us = fraction(v.get(5).map_or("", |v| v.as_str()))?;
        Ok(Self {
            micros: micros(h, m, sec, us)? * if &v[1] == "-" { -1 } else { 1 },
            ..Default::default()
        })
    }
    /// Parse signed numeric calendar and clock terms.
    pub fn from_date_string(mut s: &str) -> Result<Self> {
        if s.len() > 4096 {
            return Err(Error::Limit);
        }
        let mut d = Self::default();
        for _ in 0..64 {
            let v =
                pattern!(r"(?i)^([+-]?[0-9]{1,8})\s*(year|month|week|day|hour|minute|second|microsecond)s?")
                    .captures(s.trim_start())
                    .ok_or(Error::Format)?;
            let n = number(&v[1])?;
            let add = |p: &mut i32, val: i32| -> Result<()> {
                *p = p.checked_add(val).ok_or(Error::Limit)?;
                Ok(())
            };
            let delta = match v[2].to_ascii_lowercase().as_str() {
                "year" => {
                    add(&mut d.years, n)?;
                    0
                }
                "month" => {
                    add(&mut d.months, n)?;
                    0
                }
                "week" => {
                    add(&mut d.days, n * 7)?;
                    0
                }
                "day" => {
                    add(&mut d.days, n)?;
                    0
                }
                "hour" => micros(n, 0, 0, 0)?,
                "minute" => micros(0, n, 0, 0)?,
                "second" => micros(0, 0, n, 0)?,
                _ => i64::from(n),
            };
            d.micros = d.micros.checked_add(delta).ok_or(Error::Limit)?;
            s = s.trim_start()[v[0].len()..].trim_start();
            if s.is_empty() {
                return Ok(d);
            }
        }
        Err(Error::Limit)
    }
}
/// Parse a Jiff layout in the supplied zone. Explicit offsets identify instants.
/// Equivalent to `Period::fromFormat`.
pub fn from_format(layout: &str, s: &str, z: Tz) -> Result<DatePoint> {
    if layout.len() > 256 || s.len() > 4096 {
        return Err(Error::Limit);
    }
    if layout == "%+" {
        return DatePoint::from_date(s.parse().map_err(|_| Error::Format)?, z);
    }
    let tm = jiff::fmt::strtime::parse(layout, s).map_err(|_| Error::Format)?;
    if let Ok(t) = tm.to_timestamp() {
        return DatePoint::from_date(t, z);
    }
    local(tm.to_datetime().map_err(|_| Error::Format)?, z)
}
impl Bounds {
    /// Equivalent to `Bounds::parse`.
    pub fn parse(s: &str, bourbaki: bool) -> Result<(&str, &str, Self)> {
        if s.len() < 3 || s.len() > 4096 {
            return Err(Error::Format);
        }
        let (l, r) = if bourbaki { (b']', b'[') } else { (b'(', b')') };
        let a = s.as_bytes()[0];
        let e = s.as_bytes()[s.len() - 1];
        if a != b'[' && a != l || e != b']' && e != r {
            return Err(Error::Format);
        }
        let body = &s[1..s.len() - 1];
        if body.contains(['[', ']']) || !bourbaki && body.contains(['(', ')']) {
            return Err(Error::Format);
        }
        let (start, end) = body.split_once(',').ok_or(Error::Format)?;
        if end.contains(',') {
            return Err(Error::Format);
        }
        Ok((start.trim(), end.trim(), Self::new(a == b'[', e == b']')))
    }
    /// Equivalent to `Bounds::build`.
    pub fn build(self, a: &str, e: &str, bourbaki: bool) -> String {
        let l = if self.is_start_included() {
            '['
        } else if bourbaki {
            ']'
        } else {
            '('
        };
        let r = if self.is_end_included() {
            ']'
        } else if bourbaki {
            '['
        } else {
            ')'
        };
        format!("{l}{a}, {e}{r}")
    }
}
impl Period {
    /// Parse a date pair, shortened end or ISO duration.
    pub fn from_iso8601(layout: &str, s: &str, z: Tz, b: Bounds) -> Result<Self> {
        if s.len() > 4096 {
            return Err(Error::Limit);
        }
        let (a, e) = s.split_once('/').ok_or(Error::Format)?;
        let a = a.trim();
        let e = e.trim();
        if a.starts_with('P') {
            return Self::before(from_format(layout, e, z)?, Duration::from_iso_string(a)?, b);
        }
        if e.starts_with('P') {
            return Self::after(from_format(layout, a, z)?, Duration::from_iso_string(e)?, b);
        }
        let re = pattern!(r"[0-9]+");
        let n = re.find_iter(e).count();
        let left: Vec<_> = re.find_iter(a).collect();
        if n == 0 || n > left.len() {
            return Err(Error::Format);
        }
        let mut end = e.to_owned();
        if n < left.len() {
            end.insert_str(0, &a[..left[left.len() - n].start()])
        }
        Self::from_date(from_format(layout, a, z)?, from_format(layout, &end, z)?, b)
    }
    fn notation(layout: &str, s: &str, z: Tz, bourbaki: bool) -> Result<Self> {
        let (a, e, b) = Bounds::parse(s, bourbaki)?;
        Self::from_date(from_format(layout, a, z)?, from_format(layout, e, z)?, b)
    }
    /// Equivalent to `Period::fromBourbaki`.
    pub fn from_bourbaki(layout: &str, s: &str, z: Tz) -> Result<Self> {
        Self::notation(layout, s, z, true)
    }
    /// Parse ISO 80000 brackets with an explicit date layout.
    pub fn from_iso80000(layout: &str, s: &str, z: Tz) -> Result<Self> {
        Self::notation(layout, s, z, false)
    }
    fn render(self, layout: &str, bourbaki: bool) -> Result<String> {
        if layout.len() > 256 {
            return Err(Error::Limit);
        }
        let f = |t: DatePoint| t.format(layout);
        Ok(self.b.build(&f(self.start)?, &f(self.end)?, bourbaki))
    }
    /// Equivalent to `Period::toBourbaki`.
    pub fn to_bourbaki(self, layout: &str) -> Result<String> {
        self.render(layout, true)
    }
    /// Format ISO 80000 brackets in the endpoints’ local zones.
    pub fn to_iso80000(self, layout: &str) -> Result<String> {
        self.render(layout, false)
    }
}

/// Parse RFC 3339, a local timestamp or a date in a named time zone.
pub fn from_date_string(s: &str, z: Tz) -> Result<DatePoint> {
    for layout in ["%+", "%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%d"] {
        if let Ok(t) = from_format(layout, s, z) {
            return Ok(t);
        }
    }
    Err(Error::Format)
}
