# Development log

## 0.1.0-alpha.1 · Pre-alpha simulator

- Added Rust interfaces for discovery, device sessions, transaction review and response checks.
- Exercised simulated approval, rejection, mismatched replies, cancellation and disconnects.
- Added a three-platform CI workflow, clean build comparison and a CycloneDX inventory. Demo signing is disabled by default.
- Published a [12-week plan](docs/PLAN.md) and [local test evidence](docs/EVIDENCE.md).

The simulator cannot communicate with physical wallets or sign payments. No production binaries are available.
