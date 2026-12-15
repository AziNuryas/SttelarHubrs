//! Rate limiter fixed-window per kunci (port dari `lib/api/rate-limit.mjs` lama).
//! In-memory per instance — sama seperti versi lama; untuk multi-instance
//! ganti ke Redis (tercatat di audit keamanan, bukan disembunyikan).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::error::AppError;

pub struct FixedWindowLimiter {
    limit: u32,
    window: Duration,
    inner: Mutex<HashMap<String, (u32, Instant)>>,
}

impl FixedWindowLimiter {
    pub fn new(limit: u32, window: Duration) -> Self {
        Self {
            limit,
            window,
            inner: Mutex::new(HashMap::new()),
        }
    }

    /// Berhasil = masih dalam kuota. Ditolak tidak menambah hitungan.
    pub fn check(&self, key: &str) -> Result<(), AppError> {
        let now = Instant::now();
        let mut map = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("lock".into()))?;

        if map.len() > 4096 {
            map.retain(|_, (_, started)| now.duration_since(*started) < self.window);
        }

        let entry = map.entry(key.to_string()).or_insert((0, now));
        if now.duration_since(entry.1) >= self.window {
            *entry = (0, now);
        }
        if entry.0 >= self.limit {
            return Err(AppError::TooManyRequests);
        }
        entry.0 += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_up_to_limit_then_rejects() {
        let limiter = FixedWindowLimiter::new(2, Duration::from_secs(60));
        assert!(limiter.check("ip:1.2.3.4").is_ok());
        assert!(limiter.check("ip:1.2.3.4").is_ok());
        assert!(matches!(
            limiter.check("ip:1.2.3.4"),
            Err(AppError::TooManyRequests)
        ));
        // Kunci lain tidak ikut terblokir.
        assert!(limiter.check("ip:9.9.9.9").is_ok());
    }

    #[test]
    fn window_expiry_resets() {
        let limiter = FixedWindowLimiter::new(1, Duration::from_millis(1));
        assert!(limiter.check("k").is_ok());
        std::thread::sleep(Duration::from_millis(5));
        assert!(limiter.check("k").is_ok());
    }
}
