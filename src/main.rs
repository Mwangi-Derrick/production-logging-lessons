use rayon::prelude::*;
use std::io::{BufWriter, Write};
use std::time::Instant;

// Benchmark configuration
const ITERATIONS: usize = 10_000_000; // 10 million
const SUPPRESS_OUTPUT: bool = true; // Set to true to suppress actual output and just count bytes

#[derive(Default)]
struct CountingSink {
    bytes: usize,
}

impl Write for CountingSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.bytes = self.bytes.saturating_add(buf.len());
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn main() {
    println!("=== Printing Performance Benchmark ===");
    println!("Iterations: {}", ITERATIONS);
    println!(
        "Output: {}\n",
        if SUPPRESS_OUTPUT { "suppressed" } else { "enabled" }
    );
    
    // Warm-up runs
    benchmark_scalar_warmup();
    benchmark_rayon_warmup();
    
    // Actual benchmarks
    let scalar_time = benchmark_scalar();
    let rayon_time = benchmark_rayon();
    
    println!("\n=== Results ===");
    println!("Scalar (single-threaded): {:?}", scalar_time);
    println!("Rayon (parallel):          {:?}", rayon_time);
    
    if scalar_time < rayon_time {
        println!("✓ Scalar was {:.2}x faster", 
                 rayon_time.as_secs_f64() / scalar_time.as_secs_f64());
    } else {
        println!("✓ Rayon was {:.2}x faster", 
                 scalar_time.as_secs_f64() / rayon_time.as_secs_f64());
    }
}

// Scalar benchmark with output buffering
fn benchmark_scalar() -> std::time::Duration {
    println!("\n--- Scalar Benchmark ---");

    let start = Instant::now();

    if SUPPRESS_OUTPUT {
        let mut sink = CountingSink::default();
        for i in 0..ITERATIONS {
            writeln!(sink, "{}", i).expect("Write failed");
        }
        std::hint::black_box(sink.bytes);
    } else {
        let stdout = std::io::stdout();
        let mut handle = BufWriter::new(stdout.lock());
        for i in 0..ITERATIONS {
            writeln!(handle, "{}", i).expect("Write failed");
        }
        handle.flush().expect("Flush failed");
    }
    
    let duration = start.elapsed();
    println!("Completed {} iterations in {:?}", ITERATIONS, duration);
    duration
}

// Rayon parallel benchmark - Fixed version using String accumulation
fn benchmark_rayon() -> std::time::Duration {
    println!("\n--- Rayon Parallel Benchmark ---");
    
    let start = Instant::now();
    
    let n_threads = rayon::current_num_threads();
    let chunk_size = (ITERATIONS + n_threads - 1) / n_threads;

    if SUPPRESS_OUTPUT {
        // Parallel processing: each thread counts formatted bytes without doing I/O.
        let total_bytes: usize = (0..n_threads)
            .into_par_iter()
            .map(|t| {
                let start = t * chunk_size;
                let end = (start + chunk_size).min(ITERATIONS);
                if start >= end {
                    return 0usize;
                }

                let mut sink = CountingSink::default();
                for i in start..end {
                    writeln!(sink, "{}", i).expect("Write failed");
                }
                sink.bytes
            })
            .sum();
        std::hint::black_box(total_bytes);
    } else {
        // Parallel processing: each thread formats into its own buffer.
        let results: Vec<Vec<u8>> = (0..n_threads)
            .into_par_iter()
            .map(|t| {
                let start = t * chunk_size;
                let end = (start + chunk_size).min(ITERATIONS);
                if start >= end {
                    return Vec::new();
                }

                let mut buffer = Vec::with_capacity((end - start) * 12);
                for i in start..end {
                    writeln!(&mut buffer, "{}", i).expect("Write failed");
                }
                buffer
            })
            .collect();

        // Single-threaded final output (avoids lock contention)
        let stdout = std::io::stdout();
        let mut handle = BufWriter::new(stdout.lock());
        for result in results {
            handle.write_all(&result).expect("Write failed");
        }
        handle.flush().expect("Flush failed");
    }
    
    let duration = start.elapsed();
    println!("Completed {} iterations in {:?}", ITERATIONS, duration);
    duration
}

// Warm-up runs
fn benchmark_scalar_warmup() {
    if SUPPRESS_OUTPUT {
        let mut sink = CountingSink::default();
        for i in 0..100_000 {
            writeln!(sink, "{}", i).unwrap();
        }
        std::hint::black_box(sink.bytes);
    } else {
        let stdout = std::io::stdout();
        let mut handle = BufWriter::new(stdout.lock());
        for i in 0..100_000 {
            writeln!(handle, "{}", i).unwrap();
        }
        handle.flush().unwrap();
    }
}

fn benchmark_rayon_warmup() {
    let iterations = 100_000usize;
    let n_threads = rayon::current_num_threads();
    let chunk_size = (iterations + n_threads - 1) / n_threads;

    if SUPPRESS_OUTPUT {
        let total_bytes: usize = (0..n_threads)
            .into_par_iter()
            .map(|t| {
                let start = t * chunk_size;
                let end = (start + chunk_size).min(iterations);
                if start >= end {
                    return 0usize;
                }

                let mut sink = CountingSink::default();
                for i in start..end {
                    writeln!(sink, "{}", i).unwrap();
                }
                sink.bytes
            })
            .sum();
        std::hint::black_box(total_bytes);
    } else {
        let results: Vec<Vec<u8>> = (0..n_threads)
            .into_par_iter()
            .map(|t| {
                let start = t * chunk_size;
                let end = (start + chunk_size).min(iterations);
                if start >= end {
                    return Vec::new();
                }

                let mut buffer = Vec::with_capacity((end - start) * 12);
                for i in start..end {
                    writeln!(&mut buffer, "{}", i).unwrap();
                }
                buffer
            })
            .collect();

        let stdout = std::io::stdout();
        let mut handle = BufWriter::new(stdout.lock());
        for result in results {
            handle.write_all(&result).unwrap();
        }
        handle.flush().unwrap();
    }
}
