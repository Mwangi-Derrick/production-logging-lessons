use production_logging_lessons::{CountingSink, env_usize, time_it};
use rayon::prelude::*;
use std::io::Write;
use std::sync::Mutex;

fn main() {
    let iterations = env_usize("ITER", 1_000_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    eprintln!("printing_parallel_stdout_naive");
    eprintln!(
        "ITER={iterations} OUTPUT={} THREADS={}",
        if suppress { 0 } else { 1 },
        rayon::current_num_threads()
    );

    if suppress {
        // Still demonstrates per-iteration synchronization cost (mutex).
        let sink = Mutex::new(CountingSink::default());
        let (_unused, _elapsed) = time_it("par loop (suppressed + mutex)", || {
            (0..iterations).into_par_iter().for_each(|i| {
                let mut guard = sink.lock().unwrap();
                writeln!(&mut *guard, "{i}").unwrap();
            });
        });
        std::hint::black_box(sink.lock().unwrap().bytes);
        return;
    }

    let (_unused, _elapsed) = time_it("par loop (stdout + mutex)", || {
        (0..iterations)
            .into_par_iter()
            .for_each(|i| println!("{i}"));
    });
}
