# Maleficent 1

**Pre-alpha · v0.1.0-alpha.1 · Rust simulator**

> [!WARNING]
> Experimental use only. All wallet interactions are simulated. Never use real funds, private keys, PINs, passphrases or recovery phrases with this project.

Maleficent 1 explores how a cross-platform desktop client can help people check payments on hardware wallets. The design keeps secrets on the wallet, excludes WebViews and separates offline transaction review from broadcasting.

**What works today** — The Rust simulator exercises approval, rejection, cancellation and response checks using fixed test data. The simulator has no USB driver, GUI, real transaction parser, signing implementation or network client. It cannot move funds. Never give it wallet data.

## Start here

| If you are… | Open |
|---|---|
| Planning the semester | [Six sprints and acceptance tests](docs/PLAN.md) |
| Building the device layer | [Architecture](ARCHITECTURE.md) · [Rust contracts](src/lib.rs) · [Fixture adapter](src/main.rs) |
| Reviewing safety | [Threat model](THREAT_MODEL.md) · [Security checklist](SECURITY.md) |
| Reviewing a release | [Release and verification guide](docs/RELEASE.md) · [Workflow](.github/workflows/release.yml) · [Local results](docs/EVIDENCE.md) |
| Contributing | [Contributor guide](CONTRIBUTING.md) · [Development log](CHANGELOG.md) |

## Run the simulator

With Rustup and the toolchain in rust-toolchain.toml, run from this directory. Toolchain installation may require network access. The crate has no external Rust dependencies.

```sh
cargo fmt --all --check
cargo clippy --frozen --all-targets -- -D warnings
cargo test --frozen
cargo run --frozen --bin maleficent-demo
```

The four printed outcomes are an accepted fixture, user rejection, a mismatched response and late cancellation. The fixture adapter echoes a byte for testing. Production must replace both the adapter and the verifier.

## Product decisions proposed for the capstone

1. **Zero WebViews wins.** Use a native Rust UI such as Iced with compiled assets. Tauri's usual desktop frontend hosts a WebView. Yew's browser renderer needs a DOM even with local Wasm. A system WebView with a strict CSP still violates this requirement. The core is independent of this choice.
2. **Offline means offline.** The native client talks only to wallets. It accepts bounded, user-selected transaction data locally. It shows addresses on the wallet and exports verified transactions for an independent broadcaster. No in-app RPC, balances, telemetry, firmware downloads or update checks. Broadcasting submits data to a node. It cannot be done through a strictly read-only service. An online companion would require a separate decision and threat model.
3. **Secrets stay on device.** No PIN matrix, seed, recovery, passphrase text box, OS keyring or fallback to desktop entry. Hidden mode is an on-device request. A device that needs host input is unsupported for that flow.
4. **Phishing resistance is testable.** A genuine device display and independent recipient information are required. A compromised desktop can still lie. Match the destination, amount, network and fee on the device before approving.
5. **First release target.** One native executable per target OS and architecture. Test Bitcoin Signet and Ethereum Sepolia on one qualified Trezor and Ledger model each. Mainnet, additional models, tokens, more chains and QR interoperability require separate evidence.

## Development status

The first hardware milestone is a receive-address comparison on one Trezor and one Ledger using test networks. Coldcard and Keystone are later research targets. No model has been qualified yet. The [evidence ledger](docs/EVIDENCE.md) separates measured results from planned tests.

Report potential security issues privately using the [security policy](SECURITY.md). Please keep real wallet data out of issues and pull requests.

## License

Copyright © 2026 Maleficent 1 contributors. You may use this project under either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your option.
