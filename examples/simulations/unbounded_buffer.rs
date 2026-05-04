use production_logging_lessons::env_usize;

fn main() {
    let lines = env_usize("LINES", 200_000);
    let bytes_per_line = env_usize("BYTES_PER_LINE", 200);
    let max_bytes = env_usize("MAX_BYTES", 50_000_000);

    eprintln!("sim_unbounded_buffer");
    eprintln!("LINES={lines} BYTES_PER_LINE={bytes_per_line} MAX_BYTES={max_bytes}");
    eprintln!("Demonstrates why unbounded in-memory buffering is dangerous.");

    let mut buf = String::new();
    for i in 0..lines {
        if buf.len() > max_bytes {
            eprintln!("hit MAX_BYTES at i={i}, buf_len={}", buf.len());
            break;
        }
        buf.push_str("level=INFO msg=request_complete ");
        buf.push_str("payload=");
        buf.extend(std::iter::repeat('x').take(bytes_per_line));
        buf.push(' ');
        buf.push_str("i=");
        buf.push_str(&i.to_string());
        buf.push('\n');
    }

    eprintln!("final buf_len={}", buf.len());
    std::hint::black_box(buf);
}
