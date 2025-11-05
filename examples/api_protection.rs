use adaptive_ratelimit::{TokenBucket, SlidingWindow, GCRA, RateLimiter};
use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let limiter = Arc::new(TokenBucket::new(100, 10.0));

    let tasks: Vec<_> = (0..200)
        .map(|i| {
            let limiter = Arc::clone(&limiter);
            tokio::spawn(async move {
                if limiter.check() {
                    println!("Request {} allowed", i);
                } else {
                    println!("Request {} rate limited", i);
                }
            })
        })
        .collect();

    for task in tasks {
        task.await.unwrap();
    }

    println!("\n--- Sliding Window Example ---");
    let limiter = SlidingWindow::new(Duration::from_secs(1), 5);
    
    for i in 0..10 {
        if limiter.check() {
            println!("Request {} allowed", i);
        } else {
            println!("Request {} blocked", i);
        }
    }

    println!("\n--- GCRA Example ---");
    let limiter = GCRA::new(10.0, 5);
    
    for i in 0..15 {
        if limiter.check() {
            println!("Request {} allowed", i);
        } else {
            println!("Request {} blocked", i);
        }
    }
}
