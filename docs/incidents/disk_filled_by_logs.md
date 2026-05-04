# Incident: Disk Filled By Logs

**Symptoms**
- pods/VMs restart
- services fail to write temp files
- node-level pressure / eviction

**Typical root cause**
An error loop or unexpected traffic path produces logs at a rate the sink can’t handle, and retention/rotation doesn’t keep up.

**Fix patterns**
- rate limit repetitive errors
- ensure rotation + retention are configured
- protect disks with quotas / separate partitions
- prioritize alerts for “log volume exploding”
