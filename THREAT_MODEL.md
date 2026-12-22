# Threat model · offline test-network pilot

**Assets** include the user's payment intent, device secrets, account privacy, signed payloads and the integrity of the software they install. A genuine wallet with correct firmware, an independently obtained destination and a user who checks the hardware display are necessary assumptions. The desktop may be compromised. Only the hardware can protect the keys in that case.

```text
untrusted file / camera -> bounded decoder -> chain policy -> native review
                                                  |                |
                                                  |      explicit approval
                                                  v                v
external submitter <- verified export <- verifier <- adapter <-> hardware
                                                                ^
                                  trusted recipient details -> user checks screen

separate distribution path
reviewed source -> two builders per target -> compare -> sign manifest -> verify
```

The hardware link crosses a trust boundary in both directions. The submission tool is outside the application. Distribution traffic belongs to the build and verification environments. No release service belongs inside the wallet process.

| Threat | Required response | Negative test or residual risk |
|---|---|---|
| Fake installer or help screen asks for a seed | No onboarding, recovery, secret fields, external links or browser launch. Verify the release independently. | A forged desktop can imitate the UI. A seed request always means stop. |
| Clipboard or imported file substitutes a recipient | Parse once from owned bytes, show full address without truncation and compare with a trusted invoice on the device. | Substitute a middle character. Reject manually on the device. No app can infer the intended payee from a compromised invoice. |
| Malicious USB device or misleading firmware | Treat labels as data, escape controls, bound frames, enforce a reviewed support matrix and restrict driver access. | Duplicate identifiers, unknown firmware or an unsolicited secret prompt must fail closed. A vendor ID cannot establish authenticity. |
| Change theft, unexpected token call or fee inflation | Validate change locally, reject blind signing and arbitrary data, show absolute fee or worst-case fee. | Change a PSBT output or add a byte of EVM data. No signing request should be sent. |
| Edited request, reconnect or delayed approval | Bind account, network, pending review and generation. Consume once and independently validate replies. | Disconnect during review, attach a second device or cancel during I/O. No late export or automatic retry. |
| Hostile QR, file or device response | Bound bytes before allocation, counts, recursion, time and displayed strings. Fuzz each parser. | Oversized or mixed QR streams must release the camera without saving partial data. |
| Privacy leak | No telemetry, clipboard monitoring, address book sync, persistent wallet state or raw diagnostic logs. Verify offline behavior per OS. | Test with marked fixtures and inspect files, crash paths and socket activity. A signed export can expose account history. |
| Compromised CI or dependency | Review locks, audit dependencies, isolate signing, verify exact identity and rebuild from a separately controlled host. | A valid signature can cover malicious source. Two jobs on one provider share infrastructure risk. |
| Stale signed software | Independently check the expected version and commit. Reject obsolete policy snapshots and old update metadata. | Cosign authenticates provenance. It does not guarantee freshness. |

## User-facing wording

**Receive** — “Compare the entire address with your wallet screen before sharing it.”

**Send** — “Check the network, recipient, amount and fee on your wallet against your payment instructions. Reject if any detail is missing or different.”

**Unexpected prompt** — “Stop. This app never asks for your recovery words, PIN or passphrase. Disconnect the device.”

**Interrupted** — “No result was exported. Your wallet may have signed. Check its screen before starting again.”

## Remaining exposure

A hostile OS can conceal instructions, interfere with camera or USB traffic, replace exported files and steal public metadata. A malicious wallet can lie. Verify the payload again at the separate broadcaster and confirm the intended network. Offline checks cannot prove unspent state, up-to-date fees or finality. The project makes no guarantee against social engineering, physical coercion or firmware compromise.
