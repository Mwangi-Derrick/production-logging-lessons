use production_logging_lessons::{env_usize, TokenBucket};
use std::io::{BufWriter, Write};
use std::time::Instant;

fn main() {
    let errors = env_usize("ERR", 5_000_000);
    let limit_per_sec = env_usize("LIMIT_PER_SEC", 2_000);

    eprintln!("sim_log_flood");
    eprintln!("ERR={errors} LIMIT_PER_SEC={limit_per_sec}");
    eprintln!("Synthetic loop (not a real service). Demonstrates why rate limiting exists.");

    let stderr = std::io::stderr();
    let mut out = BufWriter::new(stderr.lock());
    let mut bucket = TokenBucket::new(limit_per_sec as f64, limit_per_sec as f64);

    let start = Instant::now();
    let mut logged = 0usize;
    for i in 0..errors {
        if bucket.try_take(1.0) {
            logged += 1;
            writeln!(out, "level=ERROR msg=bad_thing_happened code=E_LOOP i={i}").unwrap();
        }
    }
    out.flush().unwrap();
    let elapsed = start.elapsed();

    eprintln!(
        "done elapsed={elapsed:?} logged={logged} dropped={}",
        errors - logged
    );
}
