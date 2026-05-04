use production_logging_lessons::{Span, env_usize};

fn main() {
    let requests = env_usize("REQ", 5_000_000);

    eprintln!("monitoring_spans_overhead");
    eprintln!("REQ={requests} (toy spans; prints span timings to stderr)");

    {
        let _main = Span::new("main");
        for i in 0..requests {
            let _req = Span::new("request");
            std::hint::black_box(i.wrapping_mul(3).wrapping_add(1));
        }
    }
}
