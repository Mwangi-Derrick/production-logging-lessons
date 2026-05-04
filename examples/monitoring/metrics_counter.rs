use production_logging_lessons::{env_usize, time_it};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let requests = env_usize("REQ", 50_000_000);
    let threads = env_usize("THREADS", 8);

    eprintln!("monitoring_metrics_counter");
    eprintln!("REQ={requests} THREADS={threads} (atomic counter)");

    let counter = Arc::new(AtomicU64::new(0));
    let per_thread = (requests + threads - 1) / threads;

    let (_unused, _elapsed) = time_it("increment loop", || {
        let mut handles = Vec::with_capacity(threads);
        for t in 0..threads {
            let c = Arc::clone(&counter);
            handles.push(thread::spawn(move || {
                let start = t * per_thread;
                let end = (start + per_thread).min(requests);
                for _ in start..end {
                    c.fetch_add(1, Ordering::Relaxed);
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
    });

    eprintln!("count={}", counter.load(Ordering::Relaxed));
}
