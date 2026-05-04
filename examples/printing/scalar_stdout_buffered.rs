use production_logging_lessons::{CountingSink, env_usize, time_it};
use std::io::{BufWriter, Write};

fn main() {
    let iterations = env_usize("ITER", 1_000_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("printing_scalar_stdout_buffered");
    eprintln!("ITER={iterations} OUTPUT={}", if suppress { 0 } else { 1 });

    if suppress {
        let (bytes, _elapsed) = time_it("loop (suppressed)", || {
            let mut sink = CountingSink::default();
            for i in 0..iterations {
                writeln!(sink, "{i}").unwrap();
            }
            sink.bytes
        });
        std::hint::black_box(bytes);
    } else {
        let stdout = std::io::stdout();
        let mut out = BufWriter::new(stdout.lock());
        let (_unused, _elapsed) = time_it("loop (buffered stdout)", || {
            for i in 0..iterations {
                writeln!(out, "{i}").unwrap();
            }
        });
        out.flush().unwrap();
    }
}
