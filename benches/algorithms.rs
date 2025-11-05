use criterion::{black_box, criterion_group, criterion_main, Criterion};
use adaptive_ratelimit::{TokenBucket, SlidingWindow, GCRA, RateLimiter};
use std::time::Duration;

fn bench_token_bucket(c: &mut Criterion) {
    c.bench_function("token_bucket_check", |b| {
        let limiter = TokenBucket::new(1000, 100.0);
        b.iter(|| {
            black_box(limiter.check());
        });
    });
}

fn bench_sliding_window(c: &mut Criterion) {
    c.bench_function("sliding_window_check", |b| {
        let limiter = SlidingWindow::new(Duration::from_secs(1), 100);
        b.iter(|| {
            black_box(limiter.check());
        });
    });
}

fn bench_gcra(c: &mut Criterion) {
    c.bench_function("gcra_check", |b| {
        let limiter = GCRA::new(100.0, 10);
        b.iter(|| {
            black_box(limiter.check());
        });
    });
}

criterion_group!(benches, bench_token_bucket, bench_sliding_window, bench_gcra);
criterion_main!(benches);
