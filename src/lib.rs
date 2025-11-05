use parking_lot::Mutex;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub trait RateLimiter: Send + Sync {
    fn check(&self) -> bool;
    fn reset(&self);
}

pub struct TokenBucket {
    state: Arc<Mutex<TokenBucketState>>,
    capacity: u64,
    refill_rate: f64,
}

struct TokenBucketState {
    tokens: f64,
    last_refill: Instant,
}

impl TokenBucket {
    pub fn new(capacity: u64, refill_per_second: f64) -> Self {
        Self {
            state: Arc::new(Mutex::new(TokenBucketState {
                tokens: capacity as f64,
                last_refill: Instant::now(),
            })),
            capacity,
            refill_rate: refill_per_second,
        }
    }

    fn refill(&self, state: &mut TokenBucketState) {
        let now = Instant::now();
        let elapsed = now.duration_since(state.last_refill).as_secs_f64();
        state.tokens = (state.tokens + elapsed * self.refill_rate).min(self.capacity as f64);
        state.last_refill = now;
    }
}

impl RateLimiter for TokenBucket {
    fn check(&self) -> bool {
        let mut state = self.state.lock();
        self.refill(&mut state);
        
        if state.tokens >= 1.0 {
            state.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    fn reset(&self) {
        let mut state = self.state.lock();
        state.tokens = self.capacity as f64;
        state.last_refill = Instant::now();
    }
}

pub struct SlidingWindow {
    state: Arc<Mutex<SlidingWindowState>>,
    window_size: Duration,
    max_requests: usize,
}

struct SlidingWindowState {
    requests: Vec<Instant>,
}

impl SlidingWindow {
    pub fn new(window_size: Duration, max_requests: usize) -> Self {
        Self {
            state: Arc::new(Mutex::new(SlidingWindowState {
                requests: Vec::with_capacity(max_requests),
            })),
            window_size,
            max_requests,
        }
    }

    fn cleanup(&self, state: &mut SlidingWindowState) {
        let cutoff = Instant::now() - self.window_size;
        state.requests.retain(|&t| t > cutoff);
    }
}

impl RateLimiter for SlidingWindow {
    fn check(&self) -> bool {
        let mut state = self.state.lock();
        self.cleanup(&mut state);

        if state.requests.len() < self.max_requests {
            state.requests.push(Instant::now());
            true
        } else {
            false
        }
    }

    fn reset(&self) {
        let mut state = self.state.lock();
        state.requests.clear();
    }
}

pub struct GCRA {
    state: Arc<Mutex<GCRAState>>,
    period: Duration,
    burst: u64,
}

struct GCRAState {
    tat: Instant,
}

impl GCRA {
    pub fn new(rate_per_second: f64, burst: u64) -> Self {
        let period = Duration::from_secs_f64(1.0 / rate_per_second);
        Self {
            state: Arc::new(Mutex::new(GCRAState {
                tat: Instant::now(),
            })),
            period,
            burst,
        }
    }
}

impl RateLimiter for GCRA {
    fn check(&self) -> bool {
        let mut state = self.state.lock();
        let now = Instant::now();
        let burst_offset = self.period * self.burst as u32;

        if state.tat <= now + burst_offset {
            state.tat = state.tat.max(now) + self.period;
            true
        } else {
            false
        }
    }

    fn reset(&self) {
        let mut state = self.state.lock();
        state.tat = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn token_bucket_basic() {
        let limiter = TokenBucket::new(10, 5.0);
        
        for _ in 0..10 {
            assert!(limiter.check());
        }
        
        assert!(!limiter.check());
        
        thread::sleep(Duration::from_millis(200));
        assert!(limiter.check());
    }

    #[test]
    fn sliding_window_basic() {
        let limiter = SlidingWindow::new(Duration::from_secs(1), 5);
        
        for _ in 0..5 {
            assert!(limiter.check());
        }
        
        assert!(!limiter.check());
        
        thread::sleep(Duration::from_millis(1100));
        assert!(limiter.check());
    }

    #[test]
    fn gcra_basic() {
        let limiter = GCRA::new(10.0, 5);
        
        for _ in 0..10 {
            assert!(limiter.check());
        }
        
        assert!(!limiter.check());
    }
}
