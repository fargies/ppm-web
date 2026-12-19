/*
 ** Copyright (C) 2025 Sylvain Fargier
 **
 ** This software is provided 'as-is', without any express or implied
 ** warranty.  In no event will the authors be held liable for any damages
 ** arising from the use of this software.
 **
 ** Permission is granted to anyone to use this software for any purpose,
 ** including commercial applications, and to alter it and redistribute it
 ** freely, subject to the following restrictions:
 **
 ** 1. The origin of this software must not be misrepresented; you must not
 **    claim that you wrote the original software. If you use this software
 **    in a product, an acknowledgment in the product documentation would be
 **    appreciated but is not required.
 ** 2. Altered source versions must be plainly marked as such, and must not be
 **    misrepresented as being the original software.
 ** 3. This notice may not be removed or altered from any source distribution.
 **
 ** Author: Sylvain Fargier <fargier.sylvain@gmail.com>
 */

use tokio::{
    sync::Mutex,
    time::{Duration, Instant, sleep_until},
};

/// Rate limiter
///
/// Only one resource available evert [RATE_LIMIT_DURATION] time-slice
pub struct RateLimiter {
    duration: Duration,
    lock: Mutex<Instant>,
}

impl RateLimiter {
    pub fn new<T: Into<Duration>>(duration: T) -> Self {
        Self {
            duration: duration.into(),
            lock: Mutex::new(Instant::now()),
        }
    }
}

impl RateLimiter {
    #[tracing::instrument(skip(self))]
    pub async fn acquire(&self) {
        let start = Instant::now();
        let mut guard = self.lock.lock().await;
        sleep_until(*guard).await;
        *guard = Instant::now() + self.duration;
        tracing::debug!(elapsed = ?start.elapsed(), "rate-limited");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rate_limit() {
        let dur = Duration::from_secs(2);
        let limit = RateLimiter::new(dur);

        let now = Instant::now();
        limit.acquire().await;
        assert!(
            now.elapsed() < (dur / 2),
            "delay should be null {:?}",
            now.elapsed()
        );

        limit.acquire().await;
        assert!(
            now.elapsed() >= dur,
            "delay should be at least one rate-limit slice {:?}",
            now.elapsed()
        );
        assert!(
            now.elapsed() < dur + dur / 2,
            "delay should not be too large {:?}",
            now.elapsed()
        );
    }
}
