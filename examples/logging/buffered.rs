use production_logging_lessons::{CountingSink, env_usize, time_it};
use std::io::{BufWriter, Write};

fn main() {
    let requests = env_usize("REQ", 2_000_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("logging_buffered");
    eprintln!(
        "REQ={requests} OUTPUT={} (buffered)",
        if suppress { 0 } else { 1 }
    );

    if suppress {
        let (bytes, _elapsed) = time_it("buffered log loop (suppressed)", || {
            let mut sink = CountingSink::default();
            for i in 0..requests {
                writeln!(sink, "level=INFO msg=request_complete req_id={i}").unwrap();
            }
            sink.bytes
        });
        std::hint::black_box(bytes);
    } else {
        let stderr = std::io::stderr();
        let mut out = BufWriter::new(stderr.lock());
        let (_unused, _elapsed) = time_it("buffered log loop", || {
            for i in 0..requests {
                writeln!(out, "level=INFO msg=request_complete req_id={i}").unwrap();
            }
        });
        out.flush().unwrap();
    }
}
