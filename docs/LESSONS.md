# Lessons (Implementation Matrix)

This repo focuses on a few repeatable themes:

- **I/O dominates**: writing to a slow sink creates backpressure.
- **Shared sinks serialize**: naive parallelism can increase contention.
- **Logs are not metrics**: counters are cheap; log lines are expensive.
- **Control volume**: sampling and rate limits turn log storms into manageable signals.

## Implemented

### Printing / stdout
- `printing_scalar_stdout_naive`: baseline `println!` in a loop.
- `printing_scalar_stdout_buffered`: uses `BufWriter`.
- `printing_parallel_stdout_naive`: demonstrates contention via per-iteration synchronization.
- `printing_parallel_stdout_batched`: parallel formatting + single-threaded write.

### Logging patterns
- `logging_sync`: sync writes (shows why “log per request” hurts).
- `logging_buffered`: buffered writer.
- `logging_sampled`: log a small fraction of requests.
- `logging_rate_limited`: token bucket rate limit.

### Monitoring primitives
- `monitoring_metrics_counter`: atomic counter increment in multiple threads.
- `monitoring_structured_jsonl`: JSON lines formatting (still I/O).
- `monitoring_spans_overhead`: toy spans to illustrate instrumentation overhead.

### Simulations
- `high_traffic.rs`: loop-based load simulation with selectable logging strategy (synthetic “requests”, not HTTP).
- `log_flood.rs`: demonstrates error-log flood + rate limiting.
- `unbounded_buffer.rs`: shows why unbounded in-memory buffering is dangerous.

## Not implemented (ideas / roadmap)

These are valid topics, but they need careful scope to stay accurate and cross-platform:
- async logging with a real runtime
- OpenTelemetry / production-grade tracing
- eBPF-based observation (platform-specific)
- kernel-bypass logging, shared memory, io_uring (Linux-specific)
