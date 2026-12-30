//! Adjacent bookings have no conflict.
use laravel_rust_period::{Bounds, Period, Tz};

fn main() -> laravel_rust_period::Result<()> {
    let first = Period::from_day(2024, 2, 29, Tz::UTC, Bounds::default())?;
    let next = Period::from_day(2024, 3, 1, Tz::UTC, Bounds::default())?;
    assert!(first.abuts(next));
    assert!(!first.overlaps(next));
    Ok(())
}
