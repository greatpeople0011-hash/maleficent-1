# Security policy and release checklist

This is a simulation and design package. There are no supported production releases. Never use real funds, production keys or a recovery phrase in testing.

## Private disclosure

Use the repository’s **Security → Advisories → Report a vulnerability** option to send a private report to the maintainers. If the button is unavailable, request a private reporting channel from the maintainer without disclosing any vulnerability details. Never open a public issue or pull request containing sensitive findings.

Include a reproduction with synthetic data, the affected version, OS and model, expected and observed behavior and likely impact. Remove addresses, xpubs, device serials, raw USB traces, QR payloads and credentials. Never send seed words, PINs, passphrases or signed live transactions.

Proposed owner response targets are acknowledgement within three working days and initial assessment within seven. For a credible loss-of-funds risk, stop distribution, mark affected versions and coordinate fixes and publication with the reporter. For compromised signing access, pause the workflow, revoke affected credentials and publish a verified recovery advisory through an independent channel.

## Before claiming a hardware release

- [ ] A second reviewer confirms no secret entry, browser launcher, WebView dependency, runtime plugins, update check or networking. Inspect runtime modules and outbound traffic on each OS.
- [ ] Each advertised model, firmware, app and network combination has receive, sign, reject, cancellation, unplug and replug evidence. No blind signing. Unknown versions fail safely.
- [ ] Verify destination and fee from the same request, verify every returned signature and field, and reject stale outputs. Fuzz all file, USB and QR decoders.
- [ ] No sensitive fixtures appear in logs, screenshots, telemetry, crash reports or CI artifacts. No broad USB permissions or administrator runtime requirement.
- [ ] Format, Clippy, tests, ≥80% measured core coverage, dependency advisory and license review, and independent review of new dependencies pass. Record any exceptions with owner and expiry.
- [ ] Protected tag and signing environments, reviewed commit, clean per-target rebuild comparison, SBOM, signing evidence and consumer verification pass. Test a corrupted file and a wrong identity.
- [ ] Native platform signatures, notarization where applicable, installer smoke tests and rollback policy pass. Describe precisely which bytes reproduce.
- [ ] Confirm a working private reporting route, license texts, named maintainer, previous-version guidance and absence of unresolved high or critical findings.
