use production_logging_lessons::{CountingSink, TokenBucket, env_usize, time_it};
use std::io::{BufWriter, Write};

fn main() {
    let requests = env_usize("REQ", 5_000_000);
    let limit_per_sec = env_usize("LIMIT_PER_SEC", 1_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("logging_rate_limited");
    eprintln!(
        "REQ={requests} LIMIT_PER_SEC={limit_per_sec} OUTPUT={}",
        if suppress { 0 } else { 1 }
    );
    let mut bucket = TokenBucket::new(limit_per_sec as f64, limit_per_sec as f64);

    if suppress {
        let (bytes, _elapsed) = time_it("rate-limited log loop (suppressed)", || {
            let mut sink = CountingSink::default();
            for i in 0..requests {
                if bucket.try_take(1.0) {
                    writeln!(sink, "level=INFO msg=request_complete req_id={i}").unwrap();
                }
            }
            sink.bytes
        });
        std::hint::black_box(bytes);
        eprintln!("note: OUTPUT=0 only reports timing (no emitted lines).");
    } else {
        let stderr = std::io::stderr();
        let mut out = BufWriter::new(stderr.lock());
        let (logged, _elapsed) = time_it("rate-limited log loop", || {
            let mut logged = 0usize;
            for i in 0..requests {
                if bucket.try_take(1.0) {
                    logged += 1;
                    writeln!(out, "level=INFO msg=request_complete req_id={i}").unwrap();
                }
            }
            logged
        });
        writeln!(out, "logged={logged} dropped={}", requests - logged).unwrap();
        out.flush().unwrap();
    }
}
