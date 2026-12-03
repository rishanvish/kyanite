# kyanite_log

Logging and diagnostics (group `foundation`). No internal dependency.

- `src/logging/` — `init_logging(&LogOptions)`: human or JSON lines on stderr; `KYANITE_LOG` overrides the filter.
- `src/diagnostics/` — `FrameTimeStats`: allocation-free rolling frame-time window (mean, min, max, p95).

Engine crates log with `kyanite_log::tracing::{info, warn, error, debug}`.
