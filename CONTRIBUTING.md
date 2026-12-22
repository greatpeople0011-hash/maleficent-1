# Contributing

Use the commands in [README](README.md). Submit small changes with a threat description, sanitized regression fixture, expected user-facing error and evidence of local tests. Keep production and simulation builds separate.

For an adapter include exact model, firmware and wallet app versions, transport and OS permissions, upstream protocol references, on-device prompts and unsupported operations. Add fixtures for denial, timeout, reconnect, malformed replies and unexpected host-secret requests. Require review by someone other than the author before enabling a capability. Link source dependencies statically after review. Do not load arbitrary plugins.

For a chain include a typed request and summary, canonical decoder, exact fee calculation, independent signed-response verifier and positive and negative test vectors. Reject every unrecognized operation until reviewers qualify it. Do not log private or public wallet material.

Review Cargo.lock changes, license compatibility, advisories, unsafe code, build scripts and network use. Treat workflow and toolchain updates as security-sensitive. Report vulnerabilities using [SECURITY.md](SECURITY.md).
