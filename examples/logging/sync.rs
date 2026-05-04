use production_logging_lessons::{env_usize, time_it, CountingSink};
use std::io::{self, Write};

fn main() {
    let requests = env_usize("REQ", 200_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("logging_sync");
    eprintln!(
        "REQ={requests} OUTPUT={} (sync writes)",
        if suppress { 0 } else { 1 }
    );

    if suppress {
        let (bytes, _elapsed) = time_it("sync log loop (suppressed)", || {
            let mut sink = CountingSink::default();
            for i in 0..requests {
                writeln!(sink, "level=INFO msg=request_complete req_id={i}").unwrap();
            }
            sink.bytes
        });
        std::hint::black_box(bytes);
    } else {
        let stderr = io::stderr();
        let mut out = stderr.lock();
        let (_unused, _elapsed) = time_it("sync log loop", || {
            for i in 0..requests {
                writeln!(out, "level=INFO msg=request_complete req_id={i}").unwrap();
            }
        });
        out.flush().unwrap();
    }

    io::stderr().flush().unwrap();
}
