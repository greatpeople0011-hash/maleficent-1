# Twelve weeks to an offline signing demonstration

**Question for the defense** — Can a single native application take the same payment through two different hardware wallets while keeping all secret entry on hardware and making the released artifact independently checkable?

A solo capstone has six two-week sprints. The proposed lab pair is a Trezor Model T and a Ledger Nano S Plus, with explicit model, firmware and Ledger app versions recorded. Treat availability and clear display as hypotheses until observed. Use empty lab devices and public test networks only. A supported cell requires a physical demonstration. An emulator result is separate evidence.

## Milestones

| Sprint | First week | Second week | Pass condition and retained evidence |
|---|---|---|---|
| 1 · feasibility | **1** Obtain devices and host access. Start Apple and Windows signing enrollment. Pin the build, choose native UI and inspect dependencies. | **2** Open a device picker, probe both transports, show version and locked state. Test actual network and on-device entry support before promising either model. | Save a capability matrix and dependency tree. A refused permission, unplug and host-secret prompt all give safe exits. No browser runtime loads. |
| 2 · receive | **3** Implement fixed Bitcoin test account and device-confirmed receive address. | **4** Implement a Sepolia receive address, account switching and manual comparison prompts. Verify each vendor on both networks. | Four device/address comparisons and four rejection traces. Replugging invalidates the prior selection. A disconnected device cannot retain a green status. |
| 3 · first payment | **5** Parse a bounded PSBT, validate inputs, display the recipient, change, amount and fee. Implement the first Bitcoin adapter. | **6** Add the second adapter and independent verification. Export a signed PSBT. | Both devices sign a valid test vector. Mutated change, excessive fee, wrong account and refusal produce zero exports. Record whether a separate lab broadcaster accepted it. |
| 4 · second payment | **7** Implement native ETH type-2 transfers with empty calldata. Check chain ID, nonce, value, gas and fee caps. | **8** Repeat on both wallets. Verify sender and fields from the signed bytes before export. | Verify two positive fixtures and negative cases for wrong chain, unexpected calldata, invalid sender and cancellation. Freeze supported features. |
| 5 · release rehearsal | **9** Test USB permissions on three OSes, fuzz bounded import paths, capture network observations and measure core coverage. | **10** Run clean rebuilds, inventory dependencies, stage signing and practice public verification. | Keep paired hashes and environment records per target, test one deliberately changed artifact and log every failed gate. Prepare the disclosure channel. |
| 6 · evaluation | **11** Peer-review threats and address prompts. Record demonstration, resolve defects and finalize the proposal. | **12** Repeat frozen tests on clean hosts. Defend claims using the evidence ledger. | Deliver tagged source, instructions, test matrix, SBOM, verification material and ≤120 s demo. Use v0.1.0 only after an app workflow and all advertised gates pass. Otherwise label the result a prototype. |

## Definition of done

Mark each cell **pending**, **emulated**, **hardware pass** or **blocked**, with a link to a sanitized report. Start a separate matrix for each operating system. A broad three-OS claim requires 12 device × network × OS runs. A partial matrix earns a narrower claim.

| Lab model | Bitcoin Signet · receive / sign / reject | Ethereum Sepolia · receive / sign / reject |
|---|---|---|
| Trezor Model T | pending | pending |
| Ledger Nano S Plus | pending | pending |

Record OS and CPU, release hash, device firmware/app versions, synthetic fixture ID, displayed fields, result, independent verifier and reviewer. Do not save live addresses, xpubs or USB serial numbers. A transaction exported offline is distinct from one accepted by a node. If grading requires a network demonstration, submit only test data through a separate lab tool after export and document confirmation separately.

**Safety gates** — No secret input on host. No blind signing. No remote content or sockets opened by the application. Reject a stale response without writing a file. Exercise approval, cancellation, disconnect, timeout and wrong-device behavior. Require zero unresolved critical or high findings. Run formatting, Clippy with warnings denied, tests and measured ≥80% line coverage of the core library. A test count alone does not measure coverage.

**Scope cuts in order** — Drop QR experiments and extra models first. Schedule ERC-20 separately after the ETH gate. Limit to one account, one recipient and no balance display. Keep the second vendor and both networks as targets. If a wallet cannot display the required fields, mark that combination unsupported and demonstrate the refusal. Never replace a failed physical test with an unlabeled simulation.

## Risk register and working rhythm

| Trigger | Owner | Decision |
|---|---|---|
| Required model or network unavailable at week 2 | Student | Borrow a compatible lab model, record the change, or mark the cell blocked. |
| Driver permissions require elevated runtime access | Student | Narrow device rules and retest. Never run the app as administrator to pass. |
| Native certificate delayed at week 8 | Release lead | Keep review builds private. Separate source and simulator evidence from installer readiness. |
| Rebuild mismatch or dependency advisory | Release lead | Block that release, preserve both outputs and investigate drift. |
| Reviewer finds ambiguous confirmation or secret prompt | Student and reviewer | Disable that adapter path until a negative test and hardware retest pass. |

The student owns release duties unless another maintainer is named. Keep one active feature at a time. Each Friday link a commit, CI run, evidence and updated risks on the project board. Require a named scope cut for every addition. After week 8 accept only defects, evidence and documentation.

**Two-minute demo** — 0–15 s state limits and show the offline host. 15–40 s compare a receive address on hardware. 40–75 s review and sign a test payment. 75–100 s reject a changed request or unplug the second device. 100–120 s show paired hashes, signature verification and the remaining unsupported cells.
