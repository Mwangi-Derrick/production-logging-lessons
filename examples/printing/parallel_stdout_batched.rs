use production_logging_lessons::{CountingSink, env_usize, time_it};
use rayon::prelude::*;
use std::io::{BufWriter, Write};

fn main() {
    let iterations = env_usize("ITER", 5_000_000);
    let suppress = std::env::var("OUTPUT").as_deref() != Ok("1");

    let n_threads = rayon::current_num_threads();
    let chunk_size = (iterations + n_threads - 1) / n_threads;

    eprintln!("printing_parallel_stdout_batched");
    eprintln!(
        "ITER={iterations} OUTPUT={} THREADS={n_threads} CHUNK={chunk_size}",
        if suppress { 0 } else { 1 }
    );

    if suppress {
        let (total_bytes, _elapsed) = time_it("par format (suppressed)", || {
            (0..n_threads)
                .into_par_iter()
                .map(|t| {
                    let start = t * chunk_size;
                    let end = (start + chunk_size).min(iterations);
                    if start >= end {
                        return 0usize;
                    }
                    let mut sink = CountingSink::default();
                    for i in start..end {
                        writeln!(sink, "{i}").unwrap();
                    }
                    sink.bytes
                })
                .sum::<usize>()
        });
        std::hint::black_box(total_bytes);
        return;
    }

    let stdout = std::io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let (buffers, _elapsed) = time_it("par format + single write", || {
        (0..n_threads)
            .into_par_iter()
            .map(|t| {
                let start = t * chunk_size;
                let end = (start + chunk_size).min(iterations);
                if start >= end {
                    return Vec::new();
                }
                let mut buf = Vec::with_capacity((end - start) * 12);
                for i in start..end {
                    writeln!(&mut buf, "{i}").unwrap();
                }
                buf
            })
            .collect::<Vec<Vec<u8>>>()
    });

    for b in buffers {
        out.write_all(&b).unwrap();
    }
    out.flush().unwrap();
}
