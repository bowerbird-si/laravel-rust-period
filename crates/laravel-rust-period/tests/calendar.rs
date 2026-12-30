//! Compare calendar behaviour with the PHP fixtures.

use laravel_rust_period::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};

fn check(row: &Value) -> Result<bool> {
    let c = &row[0];
    let want = &row[1];
    let n = |i: usize| c[i].as_i64().ok_or(Error::Format);
    let z: Tz = c[0]
        .as_str()
        .ok_or(Error::Format)?
        .parse()
        .map_err(|_| Error::Format)?;
    let at = |i: i64| -> Result<DatePoint> {
        DatePoint::from_date(
            jiff::Timestamp::new(n(1)? + i, (n(2)? * 1000) as i32).map_err(|_| Error::Limit)?,
            z,
        )
    };
    let bounds = |i| -> Result<Bounds> {
        let k = n(i)?;
        Ok(Bounds::new(k < 2, k == 1 || k == 2))
    };
    let t = at(0)?;
    let a = Period::from_date(t, at(n(3)?)?, bounds(6)?)?;
    let b = Period::from_date(at(n(4)?)?, at(n(4)? + n(5)?)?, bounds(7)?)?;
    let d = Duration::from_iso_string(c[8].as_str().ok_or(Error::Format)?)?;
    let u = |v| t.unit(v, Bounds::default());
    let mut got = json!([
        a,
        b,
        a.overlaps(b),
        a.abuts(b),
        a.meets(b),
        a.is_before(b),
        a.contains(b),
        a.is_during(b),
        a.is_started_by(b),
        a.is_ended_by(b),
        a.merge(b),
        a.union(b),
        a.subtract(&[b])?,
        a.time_duration_diff(b),
        a.duration_compare(d)? as i8,
        u(Unit::IsoWeek)?,
        u(Unit::IsoYear)?,
        u(Unit::Quarter)?,
        u(Unit::Semester)?,
        u(Unit::Day)?,
        a.snap_to(Unit::Month)?,
        a.expand(d)?,
        a.to_bourbaki("%Y-%m-%d %H:%M:%S%.6f")?
    ]);
    let arr = got.as_array_mut().ok_or(Error::Format)?;
    if a.overlaps(b) {
        arr.push(json!(a.intersect(b)?));
        arr.push(json!(a.diff(b)?))
    } else {
        arr.push(json!(a.gap(b)?))
    }
    if let Some(term) = c.get(9).and_then(|v| v.as_str()) {
        let shifted = Duration::from_date_string(term)?.add_to(t)?;
        arr.push(json!(
            shifted.instant().strftime("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
        ));
    }
    // PHP 5.4.0 picks the next quarter or semester in its last month. These ports pick the one with the date.
    let month = t.wall()?.month();
    for (i, v) in arr.iter().enumerate() {
        if i == 17 && month % 3 == 0 || i == 18 && month % 6 == 0 {
            let unit = if i == 17 { Unit::Quarter } else { Unit::Semester };
            if !u(unit)?.contains_point(t) || v == &want[i] {
                eprintln!("{c} op {i} got {v}");
                return Ok(false);
            }
            continue;
        }
        if v != &want[i] {
            eprintln!("{c} op {i} got {v} want {}", want[i]);
            return Ok(false);
        }
    }
    Ok(arr.len() == want.as_array().map_or(0, Vec::len))
}
#[test]
fn calendar() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut bad = 0;
    if let Ok(path) = std::env::var("PERIOD_CORPUS") {
        let mut count = 0;
        for line in BufReader::new(std::fs::File::open(path)?).lines() {
            count += 1;
            if !check(&serde_json::from_str(&line?)?).inspect_err(|err| eprintln!("case {count}: {err}"))? {
                bad += 1
            }
        }
        assert!(count >= 20000);
        println!("{count} comparisons {bad} mismatches");
    } else {
        let data: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/calendar.json"))?;
        let cases = data["cases"].as_array().ok_or(Error::Format)?;
        assert_eq!(cases.len(), 64);
        for case in cases {
            if !check(&case["out"])? {
                eprintln!("fixture {}", case["id"]);
                bad += 1
            }
        }
    }
    assert_eq!(bad, 0);
    Ok(())
}
