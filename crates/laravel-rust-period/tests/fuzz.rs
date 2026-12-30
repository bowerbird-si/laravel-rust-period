//! Reproducible mutation targets for duration and interval parsers.
use laravel_rust_period::*;
use std::time::{Duration as Elapsed, Instant};

fn mutate(seeds: &[&str], test: impl Fn(&str)) {
    let seconds = std::env::var("PERIOD_FUZZ_SECONDS")
        .ok()
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0);
    let start = Instant::now();
    let mut state = 0x9b2c8a9e3f10ca01_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let alphabet = b"0123456789-+TZ:./,()[]PYMWDHSF \x00\n";
    let mut count = 0;
    while count < 256 || start.elapsed() < Elapsed::from_secs(seconds) {
        let mut bytes = seeds[next() % seeds.len()].as_bytes().to_vec();
        for _ in 0..=next() % 32 {
            let i = next() % (bytes.len() + 1);
            let b = alphabet[next() % alphabet.len()];
            match next() % 4 {
                0 if i < bytes.len() => {
                    bytes.remove(i);
                }
                1 if i < bytes.len() => bytes[i] = b,
                2 => bytes.insert(i, next() as u8),
                _ => bytes.insert(i, b),
            }
        }
        test(&String::from_utf8_lossy(&bytes));
        count += 1;
    }
    eprintln!("{count} inputs");
}
#[test]
fn fuzz_duration() {
    mutate(
        &[
            "PT1.23S",
            "P1Y2M",
            "999:59:59",
            "-1 month 2 days",
            "PT5M23658F",
            "",
        ],
        |s| {
            for d in [
                Duration::from_iso_string(s),
                Duration::from_time_string(s),
                Duration::from_chrono_string(s),
                Duration::from_date_string(s),
            ]
            .into_iter()
            .flatten()
            {
                if let Ok(p) = Period::from_year(2024, Tz::UTC, Bounds::default()) {
                    let _ = p.split_forward(d).take(4).count();
                }
            }
        },
    );
}
#[test]
fn fuzz_notation() {
    mutate(
        &[
            "2024-01-31/P1M",
            "2024-02-28/29",
            "[2024-01-01, 2025-01-01)",
            "Ω",
            "",
        ],
        |s| {
            let _ = Period::from_iso8601("%Y-%m-%d", s, Tz::UTC, Bounds::default());
            let _ = Period::from_iso80000("%Y-%m-%d", s, Tz::UTC);
            let _ = Period::from_bourbaki("%Y-%m-%d", s, Tz::UTC);
        },
    );
}
