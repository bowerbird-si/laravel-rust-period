//! Interval and chart examples.
use laravel_rust_period::*;
use std::io::Write;

#[test]
fn operations() -> Result<()> {
    let b = Bounds::default();
    let p = Period::from_iso8601("%Y-%m-%d", "2024-01-31/P1M", Tz::UTC, b)?;
    assert_eq!(p.to_iso80000("%Y-%m-%d")?, "[2024-01-31, 2024-03-02)");
    assert_eq!(
        p,
        Period::from_bourbaki("%Y-%m-%d", "[2024-01-31, 2024-03-02[", Tz::UTC)?
    );
    assert_eq!(
        p,
        Period::from_iso80000("%Y-%m-%d", "[2024-01-31, 2024-03-02)", Tz::UTC)?
    );
    assert_eq!(
        Period::from_iso8601("%Y-%m-%d", "2024-02-28/29", Tz::UTC, b)?.time_duration(),
        86400
    );
    assert!(Period::from_timestamp(5, 2, b).is_err());
    assert_eq!(Duration::from_chrono_string("1:02.03")?.micros, 62030000);
    assert_eq!(Duration::from_time_string("-1:02")?.micros, -3720000000);
    assert_eq!(Duration::from_date_string("-1 day +2 hours")?.days, -1);
    assert_eq!(
        Duration::from_iso_string("PT5M23658F")?,
        Duration::from_iso_string("P0000-00-00T00:05:00.023658")?
    );
    let a = Period::from_timestamp(0, 20, b)?;
    let c = Period::from_timestamp(10, 30, b)?;
    let mut s = Sequence(vec![a, c]);
    assert_eq!(s.get(-1)?, c);
    assert!(s.get(-3).is_err());
    assert_eq!(s.intersections()?.0, vec![a.intersect(c)?]);
    assert_eq!(s.unions().length(), Some(a.merge(c)));
    assert!(s.gaps()?.0.is_empty());
    assert_eq!(s.remove(0)?, a);
    s.insert(0, a)?;
    s.set(-1, c)?;
    assert_eq!(s.total_time_duration(), 40);
    assert!(a.gap(c).is_err());
    assert!(a.intersect(p).is_err());
    let step = Duration::from_seconds(7, 0)?;
    assert_eq!(a.range_backwards(step).collect::<Result<Vec<_>>>()?.len(), 2);
    assert_eq!(a.split_backwards(step).collect::<Result<Vec<_>>>()?.len(), 3);
    assert_eq!(a.split_forward(step).collect::<Result<Vec<_>>>()?.len(), 3);
    assert_eq!(
        a.range_forward(Duration::default()).nth(1),
        Some(Err(Error::Step))
    );
    let huge = Period::from_timestamp(0, 31556952000, b)?;
    assert_eq!(
        huge.range_forward(Duration::from_seconds(0, 1)?)
            .take(4)
            .collect::<Result<Vec<_>>>()?
            .len(),
        4
    );
    let day = Period::from_day(2024, 3, 31, "Europe/Brussels".parse()?, b)?;
    assert_eq!(day.time_duration(), 82800);
    assert_eq!(day.date_interval()?.days, 1);
    assert_eq!(a.moved(step)?.start_date().timestamp(), 7);
    Ok(())
}
#[test]
fn chart() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let a = Period::from_timestamp(0, 20, Bounds::default())?;
    let labels = Labels {
        latin: "Z".into(),
        ..Default::default()
    };
    assert_eq!(labels.generate(2)?, ["Z", "AA"]);
    let roman = Labels {
        roman: true,
        prefix: "(".into(),
        suffix: ")".into(),
        ..Default::default()
    };
    assert_eq!(roman.format("xiv")?, "(XIV)");
    assert_eq!(roman.generate(2)?, ["()", "(I)"]);
    assert!(
        Labels {
            prefix: "\n".into(),
            ..Default::default()
        }
        .format("A")
        .is_err()
    );
    assert_eq!(
        Labels {
            start: 4,
            roman: true,
            reverse: true,
            lower: true,
            prefix: "(".into(),
            suffix: ")".into(),
            ..Default::default()
        }
        .generate(2)?,
        ["(v)", "(iv)"]
    );
    let data = Dataset::from_items(vec![Sequence(vec![a])], &labels)?;
    let mut out = vec![];
    let c = ChartConfig {
        width: 10,
        ..Default::default()
    };
    c.stroke(&data, &mut out)?;
    assert_eq!(out, b" Z [--------)\n");
    assert!(c.stroke(&data, Vec::new().by_ref()).is_ok());
    assert!(
        Labels {
            latin: "!".into(),
            ..Default::default()
        }
        .generate(1)
        .is_err()
    );
    Ok(())
}
#[test]
fn boundaries() -> Result<()> {
    use Bounds::*;
    for b in [
        IncludeStartExcludeEnd,
        IncludeAll,
        ExcludeStartIncludeEnd,
        ExcludeAll,
    ] {
        assert!(b.include_start().is_start_included() && b.include_end().is_end_included());
        assert!(!b.exclude_start().is_start_included() && !b.exclude_end().is_end_included());
        for c in [
            IncludeStartExcludeEnd,
            IncludeAll,
            ExcludeStartIncludeEnd,
            ExcludeAll,
        ] {
            assert!(b.replace_start(c).equals_start(c) && b.replace_end(c).equals_end(c))
        }
    }
    let a = Period::from_timestamp(0, 20, Bounds::default())?;
    let t = a.end_date();
    let c = Period::from_range(t..=Duration::from_seconds(3600, 0)?.add_to(t)?)?;
    assert!(
        c.is_after(a)
            && a.borders_on_start(c)
            && c.borders_on_end(a)
            && c.is_started_by(c)
            && c.is_ended_by(c)
    );
    assert!(
        t.abuts(a)
            && t.borders_on_end(a)
            && t.is_after(a)
            && t.is_starting(c)
            && t.is_during(c)
            && c.end_date().is_ending(c)
            && a.start_date().is_before(c)
    );
    let closed = a.bounded_by(IncludeAll);
    assert!(closed.meets_on_start(c) && c.meets_on_end(closed));
    let d = Duration::from_seconds(10, 0)?;
    let before = Period::before(t, d, Bounds::default())?;
    assert_eq!(Period::around(before.start_date(), d, Bounds::default())?, a);
    assert_eq!(a.move_start_date(d)?, before);
    let short = a.with_duration_after_start(d)?;
    assert!(short.abuts(before));
    assert_eq!(a.date_interval_diff(short)?.micros, -10_000_000);
    assert_eq!(d.adjusted_to(a.start_date())?, d);
    for u in [
        Unit::Second,
        Unit::Minute,
        Unit::Hour,
        Unit::Day,
        Unit::IsoWeek,
        Unit::Month,
        Unit::Quarter,
        Unit::Semester,
        Unit::Year,
        Unit::IsoYear,
    ] {
        a.snap_to(u)?;
        t.unit(u, Bounds::default())?;
    }
    let s = Sequence(vec![a, c]);
    assert!(s.every(|p| s.index_of(*p).is_some()) && s.contains(&[a, c]));
    assert_eq!(a.date_range_forward(d, false).count(), 1);
    assert_eq!(a.date_range_backwards(d, true).count(), 2);
    from_date_string("2024-02-29", Tz::UTC)?;
    Ok(())
}

#[test]
fn booking_input() -> Result<()> {
    let candidate = Period::from_iso8601("%+", "2024-02-29T23:59:59Z/PT1H", Tz::UTC, Bounds::default())?;
    let booked = Period::from_day(2024, 2, 29, Tz::UTC, Bounds::default())?;
    assert!(candidate.overlaps(booked));
    let adjacent = Period::from_iso8601(
        "%+",
        "2024-03-01T00:00:00Z/2024-03-01T01:00:00Z",
        Tz::UTC,
        Bounds::default(),
    )?;
    assert!(!adjacent.overlaps(booked));
    #[cfg(feature = "laravel")]
    let _: laravel::validation::Rule = Available(Sequence(vec![booked])).into();
    Ok(())
}

#[test]
fn repeated_hour() -> Result<()> {
    let zone: Tz = "America/New_York".parse().map_err(|_| Error::Format)?;
    // 01:30 happens twice on 31 October 2004. This is the second pass.
    let start = DatePoint::from_timestamp(1_099_204_200, zone)?;
    let day = Duration {
        days: 1,
        ..Duration::default()
    };
    let period = Period::after(start, day, Bounds::default())?;
    assert_eq!(period.start_date(), start);
    assert_eq!(period.time_duration(), 86400);
    let short = Period::from_date(
        start,
        DatePoint::from_timestamp(1_099_205_400, zone)?,
        Bounds::default(),
    )?;
    assert_eq!(short.date_interval()?, Duration::from_seconds(1200, 0)?);
    Ok(())
}

#[test]
fn quarter_and_semester() -> Result<()> {
    for month in 1..=12 {
        let point = Period::from_day(2024, month, 15, Tz::UTC, Bounds::default())?.start_date();
        let quarter = Period::from_quarter(2024, (month - 1) / 3 + 1, Tz::UTC, Bounds::default())?;
        let semester = Period::from_semester(2024, (month - 1) / 6 + 1, Tz::UTC, Bounds::default())?;
        assert!(quarter.contains_point(point) && semester.contains_point(point));
        assert_eq!(point.unit(Unit::Quarter, Bounds::default())?, quarter);
        assert_eq!(point.unit(Unit::Semester, Bounds::default())?, semester);
    }
    Ok(())
}

#[test]
fn snap_to_iso_year() -> Result<()> {
    let day = |y, m, d| Period::from_day(y, m, d, Tz::UTC, Bounds::default()).map(Period::start_date);
    for (end, want) in [
        (day(2024, 6, 15)?, day(2024, 12, 30)?),
        (day(2024, 12, 30)?, day(2024, 12, 30)?),
        (day(2025, 12, 29)?, day(2025, 12, 29)?),
        (day(2024, 1, 1)?, day(2024, 1, 1)?),
    ] {
        let got = Period::from_date(day(2023, 5, 5)?, end, Bounds::default())?.snap_to(Unit::IsoYear)?;
        assert_eq!((got.start_date(), got.end_date()), (day(2023, 1, 2)?, want));
    }
    Ok(())
}

#[test]
fn skipped_day() -> Result<()> {
    let zone: Tz = "Pacific/Apia".parse().map_err(|_| Error::Format)?;
    // Samoa had no 30 December 2011. This is 23:00 on the 29th.
    let start = DatePoint::from_timestamp(1_325_235_600, zone)?;
    let end = DatePoint::from_timestamp(1_325_241_000, zone)?;
    let period = Period::from_date(start, end, Bounds::default())?;
    assert_eq!(period.date_interval()?, Duration::from_seconds(5400, 0)?);
    Ok(())
}
