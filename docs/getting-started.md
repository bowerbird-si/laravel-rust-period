# Getting started

Install the package for Laravel for Rust 0.7.

```sh
cargo add laravel-rust-period@0.1.0
```

[Run the booking example](https://github.com/bowerbird-si/laravel-rust-period#quick-start). It constructs two adjacent days.
The first day ends at the instant the second starts. With the default bounds the two
periods abut. Include both endpoints to treat that instant as an overlap.

## Validate a booking

Use `Available` on a string field and pass the existing periods as a sequence.
The field accepts an RFC 3339 pair such as
`2024-02-29T10:00:00Z/2024-02-29T11:00:00Z`. The rule rejects empty intervals
and any overlap. Check again in the transaction that creates the booking to avoid
two simultaneous requests taking the same slot.

Use the [holidays](https://github.com/bowerbird-si/laravel-rust-holidays) package for public holidays,
[rrule](https://github.com/bowerbird-si/laravel-rust-rrule) for recurrence rules and
[ical](https://github.com/bowerbird-si/laravel-rust-ical) to read calendar files.
