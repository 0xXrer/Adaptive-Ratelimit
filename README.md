# adaptive-ratelimit

High-performance rate limiting library with multiple algorithms.

## Why

Most rate limiters are slow, inflexible, and use a single algorithm. This one gives you three battle-tested algorithms with zero-cost abstractions.

## Algorithms

**Token Bucket**
- Allows bursts
- Smooth refill
- O(1) check

**Sliding Window**
- Precise rate control
- No burst allowance
- O(n) cleanup (amortized O(1))

**GCRA (Generic Cell Rate Algorithm)**
- Used in telecom
- Memory efficient
- O(1) everything

## Usage

```rust
use adaptive_ratelimit::{TokenBucket, RateLimiter};

let limiter = TokenBucket::new(100, 10.0);

if limiter.check() {
    // allowed
} else {
    // rate limited
}
```

## Benchmarks

```bash
cargo bench
```

Token Bucket: ~15ns per check  
Sliding Window: ~50ns per check  
GCRA: ~10ns per check

## Features

- Thread-safe
- Lock-free where possible
- Zero allocations in hot path
- Production ready

## Install

```toml
[dependencies]
adaptive-ratelimit = "0.1"
```

## Examples

```bash
cargo run --example api_protection
```

## License

MIT
