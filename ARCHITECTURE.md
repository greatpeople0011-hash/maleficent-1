# Design decision · an offline native client

The prototype in [src/lib.rs](src/lib.rs) defines the session boundary. The native UI, async worker, production policies and physical adapters below are implementation work. Build them as separate Rust crates with the core as the only shared dependency. Keep the simulator in its own binary and exclude it from production builds.

## Renderer and device transport

Use native Iced widgets and packaged fonts. Exclude browser launchers, navigation handlers, embedded HTML, remote images, WebKit, WebView2, Wry and JavaScript bridges from the product. Check dependencies and loaded modules on every target. CSP is irrelevant without a document renderer. A stricter CSP cannot remove an existing engine.

Tauri 2 normally hosts HTML in the system WebView. Yew's client-side Wasm needs browser APIs. Server-side rendering produces HTML and still leaves a rendering problem. If the requirement ever changes to *no remote content*, Tauri plus bundled Yew could be reconsidered under a new review. Native USB can target hardware interfaces also exposed by WebUSB when the protocol and OS allow it. The browser WebUSB API itself is excluded.

| Candidate | Transport to investigate | Qualification before enabling |
|---|---|---|
| Trezor Model T, then Safe 3 | Native USB with a maintained Trezor protocol client | Test PIN, hidden mode, firmware and each coin prompt. Abort every host-entry request. Do not assume Model One supports device-only flows. |
| Ledger Nano S Plus, then X or Stax | Native HID with APDU framing | Check active coin app and firmware. Require on-device review, refuse blind signing, reject unexpected status words. |
| Coldcard Mk4 | Bitcoin-only USB if explicitly enabled on a lab device | Confirm exact model and protocol. Do not assume the Mk4 scans QR codes. A removable-media flow would require separate scope. |
| Keystone Pro | User-initiated QR exchange | Validate firmware, encoding, supported network and transaction type with a round trip. No automatic USB fallback. |

A model name or USB vendor ID is a discovery hint. An adapter grants a capability only when a reviewed model/firmware/app profile and the negotiated device state both allow it. Unknown combinations default to disabled. A displayed firmware version is self-reported unless verified by a supported, documented attestation mechanism. Offline firmware policy needs an authenticated local snapshot with version and expiry. Stale or unavailable metadata yields “unknown.” Never install firmware from this UI.

## Why the traits are split

- `Discovery` is an object-safe factory. Enumerate into short-lived opaque tokens and open a selected token exactly once. Manufacture tokens in the worker, invalidate them on every topology change and check the model again at open.
- `Wallet` owns a live handle. Mutable operations serialize device traffic. A read-only profile reports capabilities. A fixed account per network avoids arbitrary derivation paths supplied by the UI. Select by mode only. A hidden account never takes a passphrase parameter.
- `Policy` is a trusted, compiled-in chain implementation. Parse the exact owned request for display, derive receive addresses independently and validate the device reply. Select this implementation in trusted application code. A plugin must never supply its own verifier.
- `Session::review` consumes the session. `Review` privately owns the request, session, deadline and summary. The UI can read the summary and send a decision. `approve(self)` accepts no replacement bytes, asks the device, verifies the response and consumes the review even on error. Reject by dropping it. This trades reconnection cost for simple invalidation.
- The Rust boundary prevents some accidental misuse. It cannot authenticate a device or prove a human read a screen. The demo verifier accepts an echo solely to test plumbing. Never wire it to hardware.

## Async integration pattern

Use a bounded command queue and a single long-lived blocking worker for each selected handle. Construct the driver *inside* that thread. Neither a vendor handle nor a pending review needs to cross a thread boundary. A native UI runtime can await a response through a oneshot channel. Never hold a UI lock across USB I/O.

```text
UI                         worker owns handle                  device
select(token, mode)   ->   open / check profile / select    -> unlock on wallet
review(id, bytes)     ->   parse once, keep Review locally
                      <-   display(id, safe summary)
approve(id)           ->   consume matching Review          -> confirm or refuse
                      <-   verified export or terminal error
cancel / unplug       ->   mark Stop, invalidate id, close, ignore late replies
```

Give each operation a fresh monotonic generation and deadline. Keep one active request and return Busy on contention. Match both connection generation and review ID before approval and before delivering a result. An edit, app switch, new account, transport reset or reconnect drops the review. Poll short bounded reads and check a cloned Stop between frames. A cancellation flag cannot interrupt an indefinitely blocked driver. Use its timeout or abort facility, quarantine a stuck worker and require a fresh session. Do not automatically resend a signing request. After a timeout, warn that the device may have signed even if no export occurred.

For QR, replace USB enumeration with explicit pairing. Cap total decoded bytes before allocation, frame count, parser depth, elapsed time and simultaneous assemblies. Accept only the negotiated message format. Reset on mixed sessions or conflicting duplicates. Compare the signed payload against the one pending review even if the protocol has no request ID. Release the camera after each exchange.

## Production policy requirements

**Bitcoin.** Start with single-signer BIP84 test-coin account 0, PSBT v0 and SIGHASH_ALL. Pin the intended chain separately. Signet and other test networks can share address prefixes and a PSBT does not prove chain membership. Validate each previous transaction against its outpoint, amounts, input ownership and script. Require one external output and at most one change output derived from the selected internal branch. Reject duplicate inputs, unknown scripts or fields, unverified change, unexpected locktime or sequence, and fee policy violations. Compute satoshis in minus satoshis out using checked arithmetic. Display every external output and absolute fee. Verify signatures against the expected keys and unsigned transaction and allow only expected additions to the returned PSBT. Translate PSBT data to vendor-specific signing exchanges as required.

**Ethereum.** Pin Sepolia chain ID 11155111 and the selected public address. Accept only canonical type-2 native transfers, one address, empty calldata and empty access list. Reject contract creation and unknown fields. Check nonce, value, gas limit, maximum fee and priority fee with exact integers. Reject out-of-range inputs before narrowing. The sample u128 fields bound the prototype. Use checked 256-bit intermediates for production fee calculations. Display maximum gas cost as gas limit × max fee per gas, separately from the value. Check priority fee ≤ max fee. Decode the response, verify the sender and compare every unsigned field. Offline operation cannot establish current nonce, balance, inclusion or whether the destination is a contract.

**Next chain gates.** ERC-20 transfers require chain-specific pinned token metadata, an allowlisted contract, exact method and length checks, recipient and raw-unit decoding, and clear display of token, destination and amount on hardware. Refuse approvals, arbitrary calldata and opaque messages. Every additional chain needs typed intent, an independent verifier, public positive and negative fixtures and a named hardware matrix. Register approved adapters at compile time. No runtime code downloads.

## Primary references

[Tauri architecture](https://v2.tauri.app/concept/architecture/) · [Yew](https://github.com/yewstack/yew) · [WebUSB](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) · [Iced](https://iced.rs/) · [Trezor firmware and protocol](https://github.com/trezor/trezor-firmware) · [Ledger device libraries](https://github.com/LedgerHQ/ledger-live) · [BIP 174](https://bips.dev/174/) · [BIP 84](https://bips.dev/84/) · [EIP-1559](https://eips.ethereum.org/EIPS/eip-1559)
