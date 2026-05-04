use production_logging_lessons::{env_usize, time_it};
use std::io::{BufWriter, Write};

fn main() {
    let events = env_usize("EV", 2_000_000);

    eprintln!("monitoring_structured_jsonl");
    eprintln!("EV={events} (JSON lines to stderr)");

    let stderr = std::io::stderr();
    let mut out = BufWriter::new(stderr.lock());

    let (_unused, _elapsed) = time_it("json log loop", || {
        for i in 0..events {
            // Minimal JSON; enough to show structured logging mechanics and cost.
            writeln!(
                out,
                "{{\"level\":\"INFO\",\"event\":\"request_complete\",\"req_id\":{i}}}"
            )
            .unwrap();
        }
    });

    out.flush().unwrap();
}
