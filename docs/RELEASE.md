# Build, sign and verify

**Boundary.** The included workflow stages a draft for a fixture simulator only. It has no production signing keys, installer scripts, auto-updater or app release trigger. A passing comparison says two build jobs produced identical executable bytes on a target. It does not prove independent reproducibility across arbitrary machines.

## Configure before a signing run

1. Put the contents of this project at the GitHub repository root. Protect main, the workflow, ci directory and toolchain files with review requirements. Create a tag ruleset restricting creation, deletion and updates for `demo-v*`. Restrict tag creation to reviewed commits on the protected branch. Verify the commit manually before approving a release.
2. Create `demo-signing` and `demo-release` environments. Restrict deployments to the protected demo tags and require independent approval. Check these features are available on the selected plan. Do not enable signing if protections are missing. Grant Actions only the permissions declared per job. Leave the repository variable `DEMO_SIGNING_ENABLED` unset during development. Set it to `true` only when the protections and independent review are in place.
   The JSON files in [.github/rulesets](../.github/rulesets) are import templates. Apply both in Settings → Rules → Rulesets. One limits creation to repository admins. The other prevents changes or deletion even by admins while enabled. Files in Git alone do not enforce rules.
3. Use an ordinary PR or a manual dispatch first. Inspect the paired binaries and version reports. A protected tag push such as `demo-v0.1.0` is the only signing trigger. The workflow does not publish the draft. Keyless signing uses GitHub OIDC and public Sigstore services. The signing identity and digest enter a public transparency log. Never include private data.
4. Compare the tag and workflow identity via a trusted channel. The signer downloads the compared files, checks their hashes, signs SHA256SUMS and immediately verifies the bundle. It has no release-write permission. The separate draft job can write releases but cannot obtain an OIDC token. Verify the draft assets again as a consumer before publishing.

## What is fixed and what can drift

The workflow fixes Rust in rust-toolchain.toml, commits Cargo.lock, pins action commits, verifies the Cosign Linux download by SHA-256 and pins cargo-cyclonedx with its lockfile. The Rust compilation uses `--frozen`, clean outputs, one codegen unit, remapped paths and the Git commit time. It sets deterministic linker options for MSVC and macOS. Linux also measures src/lib.rs line coverage with the matching LLVM tools.

| Runner | Expected host | Compared bytes |
|---|---|---|
| ubuntu-24.04 | x86_64-unknown-linux-gnu | stripped ELF executable |
| windows-2025 | x86_64-pc-windows-msvc | PE executable before Authenticode |
| macos-15 | aarch64-apple-darwin | Mach-O before distribution signing, possibly ad hoc signed by the linker |

Hosted images, OS SDKs and linkers can drift. The compare step fails if the host name changes, a build is missing or executable bytes differ. Record the exact SDK, linker, system packages and tool hashes before a real release. Use a Linux build image pinned by digest and versioned macOS and Windows VM snapshots. Vendor locked dependencies and deny network access during compilation. Cargo offline mode alone cannot stop build scripts opening sockets. Review changes with cargo-audit, cargo-deny and cargo-vet under a checked-in policy when dependencies are introduced. These audits are future gates.

Two fresh jobs per OS belong to the same CI provider. Seek a second organization or university lab to rebuild the reviewed commit with its own tools and publish hashes. Do not compare binaries across different targets. When a pair differs, retain both, compare sections and timestamps with diffoscope or platform tools, and fix the source of drift before retrying. Never strip arbitrary differences after comparison to force a pass.

## Local rehearsal on Linux

Use a clean source checkout and Python 3.10+ on each builder. For a source archive without Git set SOURCE_DATE_EPOCH to the same documented Unix timestamp. Use fresh output directories.

```sh
cargo fetch --locked
cargo fmt --all --check
cargo clippy --frozen --all-targets -- -D warnings
cargo test --frozen
rustup component add llvm-tools-preview
python3 ci/coverage.py
export SOURCE_DATE_EPOCH=1700000000
python3 ci/build.py out/first
python3 ci/build.py out/second
cmp out/first/*.bin out/second/*.bin
sha256sum out/first/*.bin out/second/*.bin
cargo install --locked --version 0.5.10 cargo-cyclonedx
CARGO_NET_OFFLINE=true cargo cyclonedx --format json --spec-version 1.5 --target all --override-filename bom
```

The SBOM covers Cargo components across targets. It omits some linked native libraries. Extend it with per-package native dependencies, toolchain provenance and bundled assets before shipping the desktop app. Validate against the CycloneDX schema. The workflow currently checks format, spec version and root component only. SBOM identifiers, timestamps, build reports, signature bundles and notarization tickets may vary. They are signed via the manifest and excluded from executable comparisons.

## Verify the downloaded release

Use a separately trusted Cosign installation and a clean folder containing exactly the assets. Set REPO and TAG from an independently verified release announcement. Replace the example owner and repository below. Keep the workflow path and tag exact.

```sh
set -eu
REPO='OWNER/REPOSITORY'
TAG='demo-v0.1.0'
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity "https://github.com/$REPO/.github/workflows/release.yml@refs/tags/$TAG" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  SHA256SUMS
sha256sum --check --strict SHA256SUMS
```

Use GNU coreutils or an equivalent verifier on other platforms. Check the intended file is actually listed. Compare the source commit in the build reports with the trusted tag. Discard unlisted files. If any check fails, stop. Confirm that changing one binary fails the hash check and using the wrong workflow identity fails bundle verification. Keyless verification may need online trust-root material. Perform this on a distribution machine. The signer app never contacts Sigstore.

## From demo to production

Replace the simulator binary and release namespace, review the trusted identity again and add native packaging jobs. Retain each reproducible pre-distribution executable and digest. Bind these to the commit, build recipe, signed package hashes and SBOM in the final signed manifest. On Windows sign the executable and MSI with Authenticode. On macOS sign the app with Developer ID, notarize and staple the distribution artifact. On Linux build and compare the AppImage separately. Publish only the targets that pass. Timestamps, notarization and signatures can change packaged bytes even for identical inputs.

Keep updates manual in the offline build. For any later updater verify authenticated metadata, target OS and architecture, hashes, expiry, monotonic version and rollback protections before atomic replacement. Cosign alone supplies neither update policy nor a Tauri updater signature. A networked updater changes the project boundary and needs separate review.

[Sigstore blob verification](https://docs.sigstore.dev/cosign/verifying/verify/) · [Cargo CycloneDX](https://github.com/CycloneDX/cyclonedx-rust-cargo) · [Reproducible Builds](https://reproducible-builds.org/docs/) · [GitHub Actions security](https://docs.github.com/en/actions/reference/security/secure-use)
