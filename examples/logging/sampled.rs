use production_logging_lessons::{env_usize, time_it, CountingSink, XorShift64};
use std::io::{BufWriter, Write};

fn main() {
    let requests = env_usize("REQ", 5_000_000);
    let sample_n = env_usize("SAMPLE_1_IN", 100); // log 1/N
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("logging_sampled");
    eprintln!(
        "REQ={requests} SAMPLE_1_IN={sample_n} OUTPUT={}",
        if suppress { 0 } else { 1 }
    );

    let mut rng = XorShift64::new(0x1234_5678_9abc_def0);

    if suppress {
        let (bytes, _elapsed) = time_it("sampled log loop (suppressed)", || {
            let mut sink = CountingSink::default();
            for i in 0..requests {
                if (rng.next_u64() as usize % sample_n) == 0 {
                    writeln!(sink, "level=INFO msg=request_complete req_id={i} sampled=1").unwrap();
                }
            }
            sink.bytes
        });
        std::hint::black_box(bytes);
    } else {
        let stderr = std::io::stderr();
        let mut out = BufWriter::new(stderr.lock());
        let (_unused, _elapsed) = time_it("sampled log loop", || {
            let mut logged = 0usize;
            for i in 0..requests {
                if (rng.next_u64() as usize % sample_n) == 0 {
                    logged += 1;
                    writeln!(
                        out,
                        "level=INFO msg=request_complete req_id={i} sampled=1"
                    )
                    .unwrap();
                }
            }
            logged
        });
        out.flush().unwrap();
    }
}
