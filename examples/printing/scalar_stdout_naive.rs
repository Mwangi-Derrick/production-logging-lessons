use production_logging_lessons::{CountingSink, env_usize, time_it};
use std::io::{self, Write};

fn main() {
    let iterations = env_usize("ITER", 200_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("printing_scalar_stdout_naive");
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
        let (_unused, _elapsed) = time_it("loop (stdout)", || {
            for i in 0..iterations {
                println!("{i}");
            }
        });
        io::stdout().flush().unwrap();
    }
}
