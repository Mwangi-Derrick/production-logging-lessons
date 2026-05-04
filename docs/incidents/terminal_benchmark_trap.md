# Incident: Terminal Death (Local Dev Benchmark Trap)

**Symptoms**
- “my loop is slow”
- Ctrl+C feels delayed
- terminal becomes unresponsive

**Typical root cause**
Benchmarking with `println!` or high-volume stdout. You’re timing the terminal/log pipeline, not the code you thought you measured.

**Fix patterns**
- suppress output when benchmarking
- count bytes / black-box formatted output to keep work “real”
- prefer criterion (or similar) for microbenchmarks
