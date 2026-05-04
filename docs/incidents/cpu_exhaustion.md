# Incident: CPU Exhaustion

**Symptoms**
- p99 latency spikes
- CPU climbs and stays elevated
- throughput drops as load increases

**Typical root cause**
Synchronous per-request logging in a hot path. Even “small” log lines add up under high QPS: formatting + allocations + lock contention + I/O backpressure.

**Fix patterns**
- reduce log volume (levels, remove hot-path logs)
- sampling / rate limiting for storms
- batching (buffered writes, async appenders)
- move frequent counters to metrics instead of logs
