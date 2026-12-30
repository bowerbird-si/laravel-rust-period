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
