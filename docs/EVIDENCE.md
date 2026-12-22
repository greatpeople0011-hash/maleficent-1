# Evidence ledger · Rust simulator 0.1.0-alpha.1

This record applies only to the files in this package. All hardware tests are pending.

| Local check | Observation |
|---|---|
| Linux x86_64, rustc 1.100.1, Cargo 1.100.1 | 12 fixture tests and 2 control tests passed. Formatting and Clippy with warnings denied passed. |
| LLVM line coverage of src/lib.rs | 117 of 121 lines, 96.69%. The fixture driver and integration tests exercised this library. |
| Release executable | Two clean target directories and two different source paths on the same Linux machine produced identical bytes. Both used SOURCE_DATE_EPOCH=1700000000. |
| SHA-256 of the raw Linux demo | `57c962e49e26c6e66a22e0ea9280b080a6ccb2cfef3233d19fb5f4fa1adb5414` |
| Workflow | Static check with actionlint 1.7.12. Cosign 3.1.7 Linux download digest and expected CLI options checked. |
| Cargo inventory | [CycloneDX JSON](simulator.cdx.json) generated for the simulator only. No third-party Cargo runtime dependencies. |
| Tamper checks | ci/check_compare.py verifies a matching fixture pair, rejects a changed binary before signing and rejects a change after manifest creation. |

**Still unverified** — a live Actions run, GitHub OIDC and public transparency logging, platform signatures, packaged installers, independent rebuilds, macOS, Windows, user testing, device protocols, chain parsing, signed transaction validation, absence of runtime network activity in a future UI and full SBOM schema validation. This ledger covers local simulator tests only. The example SBOM uses a project-relative identifier in place of the original build path.

## Repeatable lab record

Copy one row per scenario. Store evidence separately after removing identifiers. A reviewer should be able to distinguish physical hardware, emulation and fixed simulation without reading the code.

| Build commit and hash | OS / arch | Device, firmware and app | Network and fixture | Prompt and expected result | Actual result | Reviewer and evidence |
|---|---|---|---|---|---|---|
| Pending | — | — | — | — | — | — |
