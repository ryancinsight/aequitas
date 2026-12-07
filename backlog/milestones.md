# Milestone ladder ([ADR 0020](../docs/adr/0020-release-scope-1-0.md))
<a id="M-published-eunomia"></a> **M-published-eunomia** (0.4.0) — complete. [Release checks and consumer verification](../gap_audit.md#aequitas-040-release-acceptance).
- exit: resolve Eunomia and Eunomia Derive 0.12.0 from crates.io with one package identity each. Record the published artifact revision and verify a fresh registry consumer.
- exit: `cargo fmt --check`, strict clippy, native/binding tests, doctests, rustdoc, no-std and default-off edges pass against the published provider.
<a id="M-1.0"></a> **M-1.0** (1.0.0) needs: M-published-eunomia — stable quantity-law release (authority-gated): gates as above plus SemVer and publish dry-run, current book/rustdoc, no open correctness item.
<a id="M-companions"></a> **M-companions** — independently qualify and publish the Rust runtime and Python adapter.

Both manifests now target 0.2.0 against published core 0.6.0; neither companion is qualified as released until its own registry receipt and fresh consumer checks pass. Stable companion releases depend on registry core 1.0.0. Each owner closes its own [consumer and promotion gates](../backlog.md#aeq-companion-qualification).
<a id="M-ecosystem"></a> **M-ecosystem** needs: M-1.0 — owner-gated leftovers (do not gate 1.0): PyPI publisher registration + wheel publication (AEQ-PY-BINDING-001), proof-tool decision (AEQ-LEAN-SPIKE-001), third-party recurseml verdict; deferred trio stays documented non-goals.
