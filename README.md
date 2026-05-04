# production-logging-lessons

Runnable Rust examples about a practical systems lesson:

> In hot paths, “logging” often costs more than the work you’re trying to observe.

This repo is designed for learning and discussion. Every example runs with:

`cargo run --release --example <name>`

## Goals / non-goals

Goals:
- show why stdout/logging can dominate runtime
- show how contention and backpressure happen
- show practical volume controls (sampling / rate limiting) and when to use counters instead

Non-goals:
- claiming “realistic HTTP benchmarking” (simulations are synthetic loops)
- providing production-grade logging libraries (examples are intentionally small)

## Examples

**Printing / stdout**
- `printing_scalar_stdout_naive`
- `printing_scalar_stdout_buffered`
- `printing_parallel_stdout_naive`
- `printing_parallel_stdout_batched`

**Logging patterns (no extra deps; `std` only)**
- `logging_sync`
- `logging_buffered`
- `logging_sampled`
- `logging_rate_limited`

**Monitoring primitives**
- `monitoring_metrics_counter`
- `monitoring_structured_jsonl`
- `monitoring_spans_overhead`

**Simulations**
- `sim_high_traffic`
- `sim_log_flood`
- `sim_unbounded_buffer`

## Common knobs

Most examples accept environment variables:
- `OUTPUT=1` to actually emit logs/prints (defaults to suppressed where applicable)
- `ITER`, `REQ`, `EV`, `THREADS` depending on the example

## Why output is suppressed by default

Terminals, log drivers, and pipes are frequently the bottleneck. Many examples default to suppressing output so you can measure formatting and synchronization overhead without benchmarking your console. When suppressed, examples still do “real work” (format + count bytes) to avoid being optimized away.

## Documentation

- `docs/LESSONS.md` for a short “implementation matrix” and what’s currently implemented.
- `docs/incidents/` for incident-style writeups you can reuse for mentoring.

## License

MIT. See `LICENSE`.
