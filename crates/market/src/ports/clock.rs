// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! The time a venue plans its requests by.

/// The wall clock.
pub trait Clock: Send + Sync {
    /// Milliseconds since the Unix epoch.
    fn now_ms(&self) -> i64;
}
