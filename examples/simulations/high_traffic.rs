use production_logging_lessons::{env_usize, TokenBucket, XorShift64};
use std::io::{BufWriter, Write};
use std::time::Instant;

fn main() {
    let seconds = env_usize("SECONDS", 5);
    let rps_target = env_usize("RPS", 100_000);
    let mode = std::env::var("MODE").unwrap_or_else(|_| "metrics".to_string());

    eprintln!("sim_high_traffic");
    eprintln!("SECONDS={seconds} RPS={rps_target} MODE={mode}");
    eprintln!("This simulates synthetic \"requests\" (loop iterations), not real HTTP.");
    eprintln!("MODE: none | sync_log | sampled_log | rate_limited_log | metrics");

    let total = seconds * rps_target;
    let start = Instant::now();

    let stderr = std::io::stderr();
    let mut out = BufWriter::new(stderr.lock());
    let mut rng = XorShift64::new(0xdead_beef_cafe_f00d);
    let mut bucket = TokenBucket::new(1_000.0, 1_000.0);

    let mut logged = 0usize;
    let mut counted = 0usize;

    for i in 0..total {
        std::hint::black_box(i.wrapping_mul(7).wrapping_add(11));

        match mode.as_str() {
            "none" => {}
            "sync_log" => {
                logged += 1;
                eprintln!("level=INFO msg=request_complete req_id={i}");
            }
            "sampled_log" => {
                if (rng.next_u64() as usize % 100) == 0 {
                    logged += 1;
                    writeln!(out, "level=INFO msg=request_complete req_id={i} sampled=1").unwrap();
                }
            }
            "rate_limited_log" => {
                if bucket.try_take(1.0) {
                    logged += 1;
                    writeln!(out, "level=INFO msg=request_complete req_id={i}").unwrap();
                }
            }
            "metrics" | _ => {
                counted += 1;
            }
        }
    }

    out.flush().ok();
    let elapsed = start.elapsed();
    eprintln!("done total={total} elapsed={elapsed:?} logged={logged} counted={counted}");
}
