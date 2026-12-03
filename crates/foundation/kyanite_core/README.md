# kyanite_core

Lowest layer of the engine (group `foundation`). No internal dependency.

- `src/error/` — `KyError`, stable `KYnnnn` codes, the code catalog (`catalog/<domain>.rs`) and the
  serializable `ErrorReport` used by `--json` outputs.
- `src/time/` — `FrameClock` (real-time or deterministic) and `FixedTimestep`.

Entry points: `KyError::new(&codes::<domain>::<NAME>, detail)`, `KyResult<T>`, `codes::lookup`.

Dependencies: `serde` only.
