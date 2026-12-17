# Aequitas gap audit

## Core 0.12.0 · unit typing

[minor] Position, absolute/gauge pressure, tagged dimensionless groups, attenuation per length, fluid markers (shear rate, kinematic viscosity, turbulent kinetic energy, kinematic pressure, dissipation, energy density), calendar elapsed time (month and year only where cftime defines them) and count calibration for horae, `Byte` with integer scales, molar attenuation, body-mass dose rate, and amplitude spectral density. `KinematicViscosity` is no longer `ThermalDiffusivity`. Wire tags 39–68 extend the vocabulary; earlier names and discriminants are unchanged. Instant stays `horae::time::Instant` (ADR 0024). Not published.

## Core 0.10.1 · semantic quantities

[patch] Exponents alone admit Hz or a nuclear `λ` for a PK elimination
constant, a reactive-power value for an apparent-power rating, `1/λ` for
`2π/λ`, and a pressure for a modulus. Four appended semantic markers (wire
tags 35–38) separate them, with no value storage. The prior 35 names keep
their order. The first-order tag is `first_order_rate_constant`, which at
25 bytes raises the vocabulary-derived coordinate name bound from 22; records
are variable-length, so earlier records decode unchanged. Public tests check laws against
closed forms, unit scales by bits, additivity, tag identity and rejected
cross-tag assignment.

## Core 0.9.0 · catalytic turnover

[minor] Exponents alone admit Hz for catalytic turnover. An appended
semantic marker (wire tag 34) distinguishes events per site per second
with no value storage. The prior 34 names remain in order. Public tests
check conversion, size, semantic identity and rejected Hz assignment.

[patch] Rebuilding the lock with Eunomia 0.12.2 drops its optional
derive dependency. Check a unique checksummed registry entry when
present or referenced, including version-qualified dependency edges.
The scalar-only graph has no such edge. Publication and downstream
registry checks remain open.

## Automatic PR verification

[patch] Head `5afb584` has two distinct CI runs. The [manual run](https://github.com/ryancinsight/aequitas/actions/runs/46924188169) started at 16:17:29 UTC on December 2. GitHub registered the [automatic PR run](https://github.com/ryancinsight/aequitas/actions/runs/46924662559) at 16:20:35 UTC. The earlier empty checks list preceded registration. The PR run passed conformance and invoked cargo-semver-checks against base `5615ccf` for core, Python and runtime. Each comparison reported no SemVer update required. The Actions history supplies no explanation for the two earlier superseded revisions without PR runs.

GitHub identified a database-related incident that delayed Actions and webhook delivery. The follow-up head `fce404e` reached GitHub at 17:45 UTC and had no Actions suite after an hour. At 18:48 UTC GitHub reported webhook deliveries had recovered and Actions was still catching up. These observations support a service-side delay. GitHub does not expose a delivery trace for each missing run. [GitHub incident](https://www.githubstatus.com/incidents/121bhnw0ptrb)

After GitHub reported webhook recovery, the [first post-recovery push](https://github.com/ryancinsight/aequitas/actions/runs/46944350481) registered automatically with action `synchronize`. Conformance repair passed. Both the supply-chain policy and offline lock-rebuild tests caught the newly yanked `pin-project-lite 0.2.17`. SemVer depends on workspace verification and skipped when those tests failed. Refreshing that single transitive entry selects the active compatible 0.2.19 while retaining the rest of the graph.

Use the PR head SHA and `pull_request` event to identify the automatic run. Its title now records the activity, including `synchronize` for a branch update. [Monitoring commands](README.md#keeping-workspace-versions-aligned)

## Automated conformance repair

[patch] On `715c86160c07`, CI detected stale lockfiles and binding outputs. A contributor still had to run each generator. The new [workflow](.github/workflows/conformance-repair.yml) runs the existing validators and repair commands in a disposable checkout of the PR head or triggering commit. A verified nonempty diff becomes a downloadable artifact. The job has read-only repository permissions.

Four end-to-end Git tests cover a clean revision, a combined stale lock and deleted binding stub, an unreadable lock requiring a verified rebuild, and an invalid independently declared dependency. The combined patch applies to a fresh copy of the triggering revision, restores both files byte-for-byte and yields an empty diff on the second run. The invalid manifest returns a failure diagnostic without offering a patch.

## Lockfile repair verification

[patch] On base `d926d270c625`, the SemVer package list included runtime after the core dependency lost its registry requirement. Cargo then rejected the runtime package because it could not normalize the path dependency. Both lockfile repair modes rewrote the repository lock before reporting a copied requirement. On Cargo 1.97, a valid external lock selected through `CARGO_RESOLVER_LOCKFILE_PATH` also let a stale repository lock pass.

- The [CLI regressions](scripts/test_lockfile_cli.py) run the installed Python interpreter, Git index and Cargo resolver against disposable copies of the working source. The combined suite passes **13 tests** after warming a new Cargo home with `--check` and running the cases offline. It follows diagnostics through repair and a second check, including malformed TOML, an absent lock and a valid working copy with a damaged staged blob.
- Both update modes validate before installing a candidate. An invalid provider resolved through a real path override preserved the pre-existing lock bytes or the absence of a lock. Four concurrent update processes produced one verified runtime version in a separate rehearsal. Explicit Rust 1.95 passed the read-only check and rejected repair before writing. The pinned Rust 1.97 toolchain supports isolated repairs.
- The CI workflow passed actionlint locally. The workspace passed formatting, Clippy, 327 native tests and 56 doctests with one ignored. A fresh registry-only Rust 1.95 consumer resolved a single core 0.5.0 for both published adapters and retained the pressure buffer values with the exact time exponent −5/2. The automatic PR run on `5afb584` subsequently passed the hosted checks.

## Workspace version conformance

[patch] The guard on planning base `31a0fe7` accepted a real locked graph with Python on local core 0.6.0 and runtime on registry core 0.5.0. Both workflow lists also omitted runtime. The updated [guard](scripts/lockfile.py) checks Cargo package IDs and workspace inheritance. CI and the Rust release workflow use its crates.io member list. The default-branch and scheduled publication paths also depend on the workspace check. The Rust release jobs read their compiler version from `rust-toolchain.toml`.

- In a temporary export, the old check passed the split graph. The new one failed and named the runtime edge and both package IDs. After inheriting the shared requirement and running `--update-workspace`, Cargo resolved one local 0.6.0 core for both 0.1.0 adapters. On the current versions the update left the committed lock byte-identical. All 74 resolved nodes, their edges and enabled features matched the base after normalizing the checkout path.
- Four offline Cargo resolver tests exercise independent versions and publication eligibility, a renamed edge to an older provider, a copied declaration with a matching resolution, and a target-specific copy. Both workflows passed actionlint 1.7.7 locally. Using that generated list, local cargo-semver-checks against the three published baselines with `--release-type minor` reported 196 passes and 57 skips per package. Hosted workflow results remain pending integration.
- On Rust 1.97.0 the workspace passed 327 native tests, 56 doctests (one ignored), formatting and all-target/all-feature Clippy. Inspection of both locally packaged adapter manifests found the registry requirement `0.5.0` with defaults disabled. Only Python requested `std`.
- A fresh Rust 1.95 registry-only consumer resolved core 0.5.0 once for itself and both published 0.1.0 adapters. Conversion of a pressure buffer retained `[3, 4]` and differentiation by the square root of time gave time exponent −5/2. The next provider release still needs its own receipt and downstream tests.

## Second-pass release audit

**Scope, December 2, 2026.** Reviewed default `4bacac3`, the prior plan `4123d9e`, and draft [#185](https://github.com/ryancinsight/aequitas/pull/185). The sparse index still lists core 0.5.0, runtime 0.1.0 and Python adapter 0.1.0 as their latest active versions. The crates.io releases and temporary local package rehearsals below are distinct.

### Reproduced correctness gaps

| Public operation | Independent expectation | Actual result and affected versions |
| --- | --- | --- |
| [Quantity integer power](src/quantity/pow.rs) | For positive integer n, 0ⁿ = 0. A length raised to n has length exponent n. | A Rust 1.95 caller evaluated `Length::<f64>::from_base(0.0).powi::<typenum::P4294967296>().into_base()` as **1.0** on both registry core 0.5.0 and main. The dimension uses the full power; the value path passes `P::to_i32()`, which yields zero for 2³². This is the first core maintenance candidate. |
| [Static dimension to Python protocol tag](crates/aequitas-python/src/tag/derive.rs) | A length exponent of 256 is outside the protocol-v1 interval [−128, 127]. Assigning it dimensionless identity loses the unit. | Using `D = Dimension<P256,Z0,Z0,Z0,Z0,Z0,Z0>`, the same caller observed `D::TAG.exponents()[0] == 0` on registry adapter 0.1.0 and main. Each type axis projects through `Integer::I8`. The [wire reader](crates/aequitas-python/src/consumer/value.rs) checks the incoming range, but the [extractor](crates/aequitas-python/src/consumer/dimensioned.rs) compares that input with the derived expected tag. The reproduced case concerns custom dimensions; it does not establish a failure for a catalog unit. |

Both probes used the public crates from an external binary on Rust 1.95.0, first against exact registry versions, then with core and binding redirected to the reviewed checkout. These are observed failures of value or identity even when compilation and API checks pass. The [stable qualification backlog item](backlog.md#aequitas-stable-qualification) owns the fix order and boundary cases.

### Release order and consumer identity

1. **Provider staging.** In a temporary export, changing only the core package version to 0.6.0 made Cargo reject Python’s inherited `^0.5.0` path requirement. Advancing the matching workspace requirement restored resolution. Locked metadata then contained local core 0.6.0 for Python, registry core 0.5.0 for runtime, and one Eunomia 0.12.1. All 327 workspace tests passed in that split graph. `cargo package --locked -p aequitas@0.6.0` verified the unpacked provider. A 0.6 registry receipt and a cross-crate exchange using it remain outstanding.
2. **Runtime staging.** A three-way merge of draft #185 with main conflicts in exactly two files: `src/dimension/exponent.rs` and `src/dimension/mod.rs`. In a separate export, retained main’s provider code, applied the draft runtime implementation and tests, and resolved its proposed 0.2.0 manifest against local core 0.6.0. All four runtime integration tests passed. An external MSRV caller reflected native +2¹²⁸ and −2¹²⁸ on separate axes in one dimension, obtaining exactly ±340282366920938463463374607431768211456. This exercise used a local patch; the draft itself still pins a Git revision.
3. **Kwavers scope.** [Kwavers main at bd5b39f](https://github.com/ryancinsight/kwavers/blob/bd5b39f708766d626cbc9e64a2e012bea610a966/Cargo.toml) requests core 0.5 and Python adapter 0.1. [Its Python consumer](https://github.com/ryancinsight/kwavers/blob/bd5b39f708766d626cbc9e64a2e012bea610a966/crates/kwavers-python/src/quantity_args/mod.rs) reuses the structural protocol and distinguishes finite-only fields from a focus-distance field allowing infinity. Released kwavers-medium 6.0.0 depends on core 0.5. The runtime derivative suite was recorded at a separate local Kwavers revision whose object is unavailable in registered history and GitHub search; it is not current consumer evidence and must be rerun against an immutable Kwavers revision before adapter qualification. Each adapter sprint must name the downstream revision and dependency graph it actually tested.

### Executed qualification probes

- **Public API.** cargo-semver-checks 0.49.0 ran for all three packages with `--release-type minor`, using `--baseline-version` 0.5.0 for core and 0.1.0 for each adapter. Each comparison reported 196 passing checks and 57 skips. This measures compatibility against those releases; rerun after fixes. The two [CI](.github/workflows/ci.yml) and [release](.github/workflows/rust-release.yml) SemVer package lists omitted runtime on that revision.
- **Wide exponents.** On Rust 1.95.0 with core defaults disabled, an external caller at main recovered sign and all 129 magnitude bits of ±2¹²⁸ for both native and typenum witnesses. Native zero visited no bits. The caller explicitly set its compiler recursion limit to 512 for these deep types.
- **Code generation.** `cargo rustc --locked --release --test codegen_equivalence -- --emit=asm` on Rust 1.97.0, aarch64-apple-darwin, emitted two calls to the same velocity routine from the [test fixture](tests/codegen_equivalence.rs). Its arithmetic body was one binary64 division followed by return. This covers that operation, compiler and target.
- **Governance.** Main protection lists verify, both Python bindings jobs, supply-chain, lockfile integrity and the Atlas conformance guard. PyPI returned 404 for aequitas-python. The registry-backed 0.6/0.2 consumer matrix, future hosted release gates and PyPI installation remain open.

## December 2026 sprint baseline

At [5615ccfd9](https://github.com/ryancinsight/aequitas/tree/5615ccfd9f3df95f34df4e4058e295f58ba24aa6) on December 2, the manifests and active crates.io versions agree: [core 0.5.0](https://crates.io/crates/aequitas/0.5.0), [runtime 0.1.0](https://crates.io/crates/aequitas-runtime/0.1.0) and [Python adapter 0.1.0](https://crates.io/crates/aequitas-python/0.1.0). The PyPI project endpoint returned 404. The runtime receipt below remains the record of its first release.

[Runtime #172](https://github.com/ryancinsight/aequitas/pull/172), [Python units #171](https://github.com/ryancinsight/aequitas/pull/171) and [core reflection #184](https://github.com/ryancinsight/aequitas/pull/184) have merged. Main also implements native signed exponent algebra and exact roots. Runtime still decodes typenum privately. [Draft #185](https://github.com/ryancinsight/aequitas/pull/185) pins a Git provider; published core 0.5.0 lacks its reflection trait. CI and release SemVer package lists cover core and Python only.

On Rust 1.97.0, `cargo nextest run --locked --workspace --all-features` passed 327 tests. `cargo test --locked --workspace --doc --all-features` passed 56 doctests with one ignored. A fresh registry-only Rust 1.95.0 consumer of core 0.5.0 resolved one Eunomia 0.12.1 and ran with core defaults on and off. Subtracting 290 K from 300 K yielded exactly 10 K and 18 °F of interval; adding the absolute readings failed at the operator with a semantic type mismatch. The stable qualification backlog item tracks the next release gates.

## Incremental release baseline

Reviewed [aequitas 0.5.0](Cargo.toml) at [e28f4b022781](https://github.com/ryancinsight/aequitas/tree/e28f4b0227811973b6d0d1723604da8ac563abb6). The exact version appears in the [registry](https://crates.io/crates/aequitas/0.5.0).

The next [patch] checkpoint uses [dimension laws](tests/dimension_laws.rs). [Target version and acceptance criteria](backlog.md#aequitas-stable-qualification).

## Runtime 0.1.0 fractional SI exponents [minor]

The local runtime crate reflects static powers into exact rationals and
shares one dimension per buffer. Property tests compare finite binary
orders with independent rational decoding and verify cancellation, with
explicit subnormal, maximum-finite and one-third cases. The all-feature
workspace passes 289 tests. The normalized runtime package builds against
published Aequitas 0.5.0, and the no-default-features build passes.
crates.io published runtime 0.1.0 on 2026-11-22. The active sparse-index
entry and the downloaded archive both have SHA-256
`86ce35356a62344c3fc70d6ea278d6595b5af24285c8b6eb3b7148fe32b38116`.
The archive records source `1ee67958fa4fc456c86f37ec72d31efce7dab2b0`,
the revision named by `crate-aequitas-runtime-v0.1.0`. Kwavers resolves
the registry package in a clean checkout without an adjacent provider.
[Registry record](https://crates.io/crates/aequitas-runtime/0.1.0)

## AEQ-PY-RUST-REGISTRY [minor] — published and verified 2026-11-21

[aequitas-python 0.1.0](https://crates.io/crates/aequitas-python/0.1.0)
uses crates.io Aequitas 0.5.0 and Eunomia 0.12.1. The normalized package
passes its Rust tests. [Kwavers #1130](https://github.com/ryancinsight/kwavers/pull/1130)
uses the published adapter and passes its required checks. The fresh
installed wheels accept physical length quantities and reject time in a
length field.

## AEQ-040-REGISTRY-EUNOMIA [minor] — published and verified 2026-11-19

Aequitas 0.4.0 resolves Eunomia and Eunomia Derive 0.12.0 from crates.io.
Eunomia's default branch declares 0.12.0 at `9ab3beda`. Its published crate
records `b2477bd8`, an ancestor of that branch. The candidate selects the
published archive. [ADR 0020](docs/adr/0020-release-scope-1-0.md) records
the release contract. The old lockfile check rejected the valid registry
lock because it required a Git source. The revised check enforces a single
checksummed registry identity for each provider crate and still runs
Cargo's locked metadata check outside the Atlas overlay.


The pre-merge release checks and required CI pass on `83419b8`. Main CI and
the [publisher](https://github.com/ryancinsight/aequitas/actions/runs/44618171100)
pass on `e28c83a`. The [release tag](https://github.com/ryancinsight/aequitas/releases/tag/crate-aequitas-v0.4.0)
and the uploaded archive both name that merge. The registry entry is active
and the downloaded archive matches its SHA-256
`469b307baf5d2068d8f2952692ab1398aecfb9eb09503c17e111ce88eb527a8f`.

A registry-only consumer with an empty Cargo cache runs on Rust 1.95.0 both
with and without default features. Its graph contains one crates.io identity
each for Aequitas 0.4.0, Eunomia 0.12.0 and Eunomia Derive 0.12.0. The consumer
asserts that 250 mV equals 0.25 V in both scalar precisions, 1250 m°C equals
a 1.25 K interval, and a 10:1 amplitude ratio yields 20 dB under the square law.

The workspace lock now selects Eunomia and Eunomia Derive 0.12.1. Both
registry archives match their checksums and record release source
`b05dc06`. The new lock passes all 190 Aequitas Rust tests on Rust
1.95. A fresh registry-only consumer also verifies the shared
`UnitScalar` contract and the corrected complex fold, real maximum, and
negative power behavior. The Aequitas 0.4.0 manifest already accepts
this patch release.
[Eunomia publisher](https://github.com/ryancinsight/eunomia/actions/runs/44627714350).

### Aequitas 0.4.0 release acceptance

- [x] [minor] Implement the current SI Brochure catalog, conversion laws,
  generic prefixes, and generated Python surface.
- [x] [minor] Migrate the manifest and lock to the published Eunomia 0.12
  line per ADR 0020.
- [x] [minor] Verify required CI, the blocking SemVer verdict, and the
  packaging dry run. [Release PR](https://github.com/ryancinsight/aequitas/pull/164) ·
  [Blocking release checks](https://github.com/ryancinsight/aequitas/actions/runs/44617203808)
- [x] [minor] Verify the crates.io receipt and a fresh Rust 1.95 consumer with
  default features enabled and disabled. [Registry release](https://crates.io/crates/aequitas/0.4.0)

## AEQ-SI-BROCHURE [minor] — integration candidate

The SI Brochure 9th edition, version 4.01 catalog covers seven base units,
22 specially named derived units, the coherent examples in Tables 5–6,
and all 23 entries in Table 8. The 24 decimal and ten binary prefixes
share the typed scalar conversion path. [ADR 0022](docs/adr/0022-si-brochure-units.md)
records the logarithmic reference contract and semantic distinctions.

Candidate based on `243844f` passes 281 workspace tests, 47 doctests
(one existing ignore), Clippy, the no-std check and generated-surface
verification. The package and provider revisions remain on the default
branch's published 0.3.2 line and the new catalog is tracked for 0.4.0.

## AEQ-EUNOMIA-010-COHORT [major] — verified published 2026-10-15

Aequitas 0.3.0 adopts published Eunomia/derive 0.10.0 source a231e54d without
Rust algorithm/test or Python API changes; Python distribution 0.1.0 remains
independent. Exact reviewed CI/API/package/ADR gates pass before normal PR136
merge. [Published source](https://github.com/ryancinsight/aequitas/commit/f9c84f8c3965fa58a71d95a2f9de975abae3a0b5)
is tree-identical to review. Publisher 38744751314 and docs deployment 38744751088
succeed; registry 0.3.0 is not yanked. Its downloaded checksum is
`18b05003076db4767bd4c721421fea137a8b06b305d6ec45b45b6487f931fd24` and
embedded VCS names that merge. Source inventory is164 law + 92 binding tests;
all 256 source cases and all 164 unchanged published law cases pass, zero skips.
The real archive resolves one registry Eunomia 0.10 identity. Strict lint/docs,
no-std and 38 doctests pass (one existing ignore); API major-sensitive rules skip
at this minor boundary, with no backward-compatibility claim. No gate, workflow,
fixture, assertion, timeout, credential or security setting changes. The
completed own backlog item is removed; other provider cohort work remains separate.

## ATLAS-AEQUITAS-AUDIT-075 — Isolated provider re-verification — closed 2026-08-16

The current provider head is `4ab0eb4` (`chore(aequitas): Promote the lint
floor to a denied workspace table`). The isolated checkout passed the
provider-owned gates from outside the Atlas umbrella overlay:

- `cargo fmt --check --manifest-path .../Cargo.toml`
- `cargo check --locked --all-features --all-targets --manifest-path .../Cargo.toml`
- `cargo clippy --locked --all-targets --all-features --manifest-path .../Cargo.toml -- -D warnings`
- `cargo nextest run --locked --all-features --manifest-path .../Cargo.toml`: 104/104 passed, 0 skipped
- `cargo test --locked --doc --all-features --manifest-path .../Cargo.toml`: 13 runtime doctests and 8 compile-fail doctests passed; 1 doctest is intentionally ignored
- `cargo doc --locked --no-deps --all-features --manifest-path .../Cargo.toml`
- `cargo deny check`: advisories, bans, licenses, and sources passed

The cargo-deny run emitted one expected `unmatched-source` warning for the
Eunomia Git source because the Atlas development overlay resolves that
dependency locally. The overlay also rewrites the local lockfile; that derived
churn was discarded and is not a provider defect. The standalone locked gates
above were run outside the overlay and did not require a lockfile rewrite.

The deferred affine-unit, integer/rational-storage, and broader-formatting
capabilities remain documented consumer-gated boundaries. No current Atlas
consumer requires them, so this increment adds no speculative API or storage
variant. The suite supplies dimension-law, conversion-property, generic-scalar,
layout, and `uom` differential evidence; it does not establish runtime
performance, memory usage, hardware behavior, or hosted release readiness.

## Escaped defects

- **A path filter ignored an input of the job it gates.** The book workflow
  ran on `docs/book/**` while its samples compile against `src/`; 82ec9b5 gave
  `Kilopascal` a second `LinearUnit`, the chapter failed E0283, and nothing ran
  for eight days. Check: 08f687c triggers on `src/**` and the manifests.
  Pattern: a `paths` filter covers the dependency closure of its job.
- **A bitwise claim tested on round numbers.** The binding's conversion test
  used seven hand-picked values and passed while 24 of 89 units differed from
  the law crate by an ulp. Check: the seeded 4,107-value sweep, introduced in
  `crates/aequitas-python/src/units/tests.rs` (3f93d67) and now in
  `units/tests/{fixtures,conversion}.rs`, shown to fail against the old
  division. Pattern: an equality claim over a domain needs a sweep.
  That sweep ran only locally until #67 (next entry).
- **A gate scoped by a comment, not by its commands.** `Cargo.toml` said gates
  covering the binding pass `--workspace`; no CI step did, and
  `default-members` kept them on the law crate. Check: #67 adds `--workspace`
  and the PR's `verify` log lists the binding's tests. Pattern: confirm a
  crate's tests appear in the CI run before naming them as a guard.
- **A book sample no local gate compiles.** The `linear_units.md` fence added
  with the unit-composition change opened with `use aequitas::...` and named
  `typenum::P2` inline, where every other Rust fence in the book opens with
  `extern crate aequitas;`. The book compiles under an edition with no extern
  prelude -- `book.toml` sets no `[rust] edition` -- so `mdbook test` failed
  with `E0433: cannot find module or crate 'aequitas'`, and the `Deploy mdBook`
  job, which triggers on `src/**`, would have failed on the same commit. Check:
  the fence now carries the prelude its seven siblings have, and
  `mdbook test docs/book` exits 0. Pattern: the Rust gates cannot see the book,
  so a sample is verified only by running the book's own gate -- the blind spot
  the workflow's `paths:` comment already describes from 82ec9b5. Caught by
  reproducing the job locally, because the hosted runs had not started.

## Closed gaps

### ADR index freshness

The generated ADR index previously retained missing and date-suffixed status
tokens despite all fifteen decision records carrying canonical accepted
statuses. It now matches the generator output and records `Accepted` for every
ADR. No decision content changed; this is documentation-derived state.

### Complex-unit conversion seam (resolved via Eunomia E-035)

The stack audit found Aequitas could convert `FloatElement` values but had no
provider-owned conversion seam for Eunomia's native complex phasors. Eunomia
now owns `UnitScalar` for every shipped real storage type and
`Complex32`/`Complex64`; Aequitas consumes that single seam, so no
overlapping real/complex conversion implementations or consumer-local
wrappers remain. Evidence: the Eunomia provider test and the Aequitas
complex-unit contract test (`test(si): Verify complex unit conversion`).
Cross-link: Eunomia ADR 0004 / gap_audit §Physical-unit scalar conversion.

### `ReciprocalVolume` vs `NumberDensity` duplicate axis

`ReciprocalVolume` duplicated the `NumberDensity` dimension axis. Resolved by
folding `ReciprocalVolume` onto `NumberDensity` as a SSOT alias — one type
identity, no redundant implementation (`d9e464a`).

### Unit-aware formatting gap

Raw scalar formatting left unit context implicit. Resolved by
`quantity::UnitDisplay` (value materialized through `Quantity::in_unit` plus
`LinearUnit::SYMBOL`), with `Debug`/`Display` parity and 5 value-semantic
tests.

### `uom` feature parity

The `uom` 0.38.0 comparison table (see [§uom gap analysis](#uom-gap-analysis))
shows the intentional boundary: Aequitas limits SI breadth to current Atlas
consumers, owns the scalar vocabulary through Eunomia, and exposes one
`Quantity<T, D>` API instead of `uom`'s closed storage-specific modules. `uom`
remains a dev-only differential oracle; no production dependency.

### Scalar-operator ergonomics gap

Consumers could only write `quantity * scalar`; the scalar-left form, in-place
`MulAssign`/`DivAssign`, and the complex-phasor equivalents were missing.
Resolved upstream as PR #21 (commit `dd0b8e1`, merge `0052b80`): commutative
scalar-left multiplication for `f32`/`f64`, compound assignment on real and
complex quantities, with 9 value-semantic tests (f32 and complex-division
paths completed in the rational-power increment).

### Rational-power dimension gap

`uom` cannot express fractional dimensions generically, so `sqrt`/`cbrt` could
not carry the halved/thirded dimension. Resolved by `SqrtDimension` and
`CbrtDimension`, which are implemented once over every typenum exponent. Each
base exponent is divided through `typenum::PartialDiv`, so an exponent that
does not divide exactly has no impl for any shape. The earlier enumeration of
nine square-root and four cube-root exponent tuples is removed; a shape
outside the SI inventory, such as length to the eighth power, roots to length
to the fourth. Semantics-marked variants (`Angle::sqrt` and `Angle::cbrt` →
dimensionless, which the Python `Angle` surface already declares;
`ReciprocalVolume::cbrt` → reciprocal length) keep their `BaseSemantics`
normalization. The eunomia-owned sign-preserving `cbrt` (`FloatElement::cbrt`)
is the scalar root; `Quantity::cbrt` uses it, and `Quantity::sqrt` uses
`powf(1/2)`.

What remains is a property of the type system, not an open gap: the impls are
proven per concrete exponent shape by trait resolution, and the group laws
those shapes rely on come from typenum, not from a proof here.

### Horizontal files split into leaves

The binding's test surface was horizontal: one `tests.rs` per module holding
every contract for that module. `units/tests.rs` kept the conversion sweep, the
sweep-input fixture and the affine offset contract in one scope, so the fixture
that certifies the oracle sat beside the claim it certifies rather than beneath
it; `consumer/tests.rs` kept the finiteness policy, the structural read and the
`Dimensioned` parameter together, which is how a `NaN` arm and a sentinel arm
that must never unify end up ordered by nothing. A 576-line
`quantity/tests.rs` was the same shape and crossed the stack's 500-line
structural target, which is what made the shape visible at all -- the other
three are 220, 348 and 386 lines, so no instrument reported them.

Resolved by splitting each file into one leaf per contract, with shared
fixtures held once: `quantity/tests/{arithmetic,comparison,construction,protocol,fixtures}`
(`83e7293`), `tag/tests/{derivation,semantics,algebra,rendering}`,
`units/tests/{inventory,lookup,conversion,affine,fixtures}` and
`consumer/tests/{dimensioned,read,finiteness,fixtures}`. Evidence: 51 test
functions identical by name before and after the second split (18/15/18);
nextest 239/239; `clippy -D warnings` over `--workspace --all-targets
--all-features`; fmt, doctests and rustdoc green; no Rust file in the member
exceeds 500 lines. Limits, stated rather than implied: this is test-module
restructuring, so it adds no coverage, changes no behaviour and does not touch
the generated surface; the pytest suite did not run in this checkout because no
wheel is built here, so the Python-side tests are unverified by this increment.
The test-tree half landed as
[#75](https://github.com/ryancinsight/aequitas/pull/75) (`e129d80`).

The production modules had the same shape and were split the same way:
`tag/model.rs` (223 lines) and `quantity/model.rs` (219) became
`tag/{model,algebra,error}` and `quantity/{model,construct,inspect,wire}`, with
`quantity/mod.rs` naming the four seams. Two mechanics are worth reusing. A
public module's doc may not link its private leaves -- `cargo doc -D warnings`
fails on it -- so the module doc names them in plain text and the links stay in
the leaves. And because field privacy is module-scoped, moving an `impl` into a
sibling leaf makes direct private-field access illegal; the leaves reach the
value through the accessors that already existed, rather than widening the
fields to `pub(super)` and giving up the invariant. Evidence: 71 function
definitions identical before and after, no generated surface touched, the same
gate set green.

The law crate had the same shape on both sides. `tests/dimension_laws.rs`
(439 lines) held 28 identities spanning seven unit domains in one scope, so a
thermal-coefficient law was ordered by nothing but the sequence in which it was
written; the three `#[path]` leaves already beside it (`dosimetry` 81, `angle`
57, `complex` 44) showed the intended grain. It is now one leaf per domain --
`kinematics`, `mechanics`, `thermal`, `transport`, `hydraulics`, `electrical`,
`radiation` -- with the three complex-valued identities moved into `complex.rs`,
whose charter already owned the value-kind axis, and with the aggregate left as
module wiring. On the production side,
`quantity/arithmetic/additive.rs` (169 lines) held the dimension-generic
`Add`/`Sub` kernel together with the nine affine temperature impls; it is now
`additive.rs` (kernel plus its private `BaseAdditiveDimension` witness) and
`affine.rs` (the one place where addition changes the dimension it started
from, documented as such in the leaf). Evidence: 40 test functions identical by
name, none added and none removed; nextest 239/239; the generator's `check` mode
reports all four artifacts current; the same gate set green. Limits: this is
restructuring, so it adds no coverage and changes no behaviour, and the Python
side remains untested here as before.

The remainder of this lane landed as
[#77](https://github.com/ryancinsight/aequitas/pull/77) (`3746b36`), which also
carried the read's last allocation and the floor move; the composed-unit work
beside it landed as [#78](https://github.com/ryancinsight/aequitas/pull/78)
(`b159a32`). The merged tree differs from #77's own head in exactly one file,
`.githooks/pre-push`, which the stack's hook sync had moved on, and in no Rust
source -- so the pull request's gates and the merged tree's gates cover the same
source. **Composed units are not a gap being closed but a capability added to a
boundary that was already documented as deferred:** `src/unit/{expression,power,
product,quotient}.rs` plus `UnitDimension` on the named markers, with the design
and its claims the authoring session's ([ADR 0018](docs/adr/0018-unit-composition.md)).
What is verified here is narrower and stated as such: the combined tree passes
fmt, `clippy -D warnings` over `--workspace --all-targets --all-features`,
nextest `252/252`, doctests, `cargo doc -D warnings`,
`--no-default-features`, `generate-surface.py check` and the SemVer check. No
performance improvement is claimed, and the 208 lines of value tests are the
ones that came with the change.

**`MassDiffusivity` is not a gap being closed but a capability added to a
boundary that was already dimension-complete:** the `m²/s` exponents already
existed three times over (`ThermalDiffusivity`, `KinematicViscosity`,
`AreaPerTime`) with no semantic distinction between mass diffusion and heat
conduction. The addition is one marker (`MassDiffusivitySemantics`), one
dimension alias, one quantity alias, and a second `LinearUnit` reading on
`SquareMeterPerSecond` — the Pascal/Stress precedent for one marker serving
two readings. It groups as a new Python class through the generator's
existing dimension grouping (regenerated artifacts committed, `check` green),
registers in the binding's `SemanticTag` vocabulary beside the other
markers, and is consumed immediately by the Fick law it was added for
(`quantity_laws/chemistry.rs`, 1 test). No existing dimension changed
meaning; `ThermalDiffusivity` and `KinematicViscosity` keep their aliases
and their classes.

**`OpticalPower` is not a gap being closed but a capability added to a
boundary that was already dimension-complete:** the `m⁻¹` exponents already
existed as `ReciprocalLength` (with the `PerMeter`/`PerCentimeter` readings
and the `Wavenumber` alias). The addition is one marker
(`OpticalPowerSemantics`), one dimension alias, one quantity alias, and one
unit (`Dioptre`, `"dpt"`). It groups as a new Python class through the
generator's existing dimension grouping (regenerated artifacts committed,
`check` green), registers in the binding's `SemanticTag` vocabulary beside
the other markers (`ALL` 27→28), and is consumed immediately by the
lensmaker law it was added for (`quantity_laws/optics.rs`, 7 tests: Snell,
critical angle, thin-lens imaging, magnification, biconvex and plano-concave
lensmaker). No existing dimension changed meaning; `ReciprocalLength` and
`Wavenumber` keep their aliases and their classes.

**`Momentum` is not a gap being closed but a capability added to a
boundary that was already dimension-complete:** the `kg·m/s` exponents had
no named dimension at all. The addition is one plain dimension alias (no
marker — momentum needs no semantic distinction the way dioptre did), one
quantity alias, and one unit (`NewtonSecond`, `"N·s"`). It groups as a new
Python class through the generator's existing dimension grouping
(regenerated artifacts committed, `check` green), needs no `SemanticTag`
registration (plain dimensions ride `BaseSemantics`), and is consumed
immediately by the relativistic-momentum law it was added for
(`quantity_laws/relativity.rs`, 9 tests: Lorentz factor, dilation,
contraction, rest/relativistic energy, momentum, invariant mass, velocity
addition subluminal and Galilean-limit). No existing dimension changed
meaning.

**`quantum` is a law leaf, not a gap being closed:** de Broglie,
photoelectric, Compton, Bohr, Heisenberg and Compton-frequency laws over
the existing exact constants (`h`, `ħ`, `k_B`, `m_e`, `e`, `ε₀`, `c`) with
no new constants, dimensions, or units
(`quantity_laws/quantum.rs`, 10 tests). Two precision notes for the next
increment. The Bohr radius composes to 5.291772105443e-11 against CODATA
5.29177210903e-11 — a 7e-10 relative composition floor from the f64
constant inputs, not an implementation error, so the orbital tests pin
1e-18 absolute rather than the CODATA ulps. And the ħ cross-check needs
12 digits (1.054571817646e-34): the 9-digit truncation disagrees with
`h/2π` at 6e-10 relative, which alone exceeds a 2π-relation bound.

**`ReciprocalVelocity` is not a gap being closed but a capability added to
a boundary that was already dimension-complete:** the `s/m` exponents had
no named dimension at all. The addition is one plain dimension alias (no
marker), one quantity alias, and no new unit (densities read in base
units). It groups as a new Python class through the generator's existing
dimension grouping (regenerated artifacts committed, `check` green), needs
no `SemanticTag` registration (plain dimensions ride `BaseSemantics`), and
is consumed immediately by the Maxwell-density law it was added for
(`quantity_laws/statistical.rs`, 6 tests: three Maxwell speeds with
ordering, equipartition, Boltzmann factor, thermal voltage, density peak
position and closed form). No existing dimension changed meaning.

**`statistical` is a law leaf, not a gap being closed:**
Maxwell–Boltzmann speeds, equipartition, Boltzmann factor, thermal
voltage, and the speed distribution over the existing exact constants
(`k_B`, `e`) with one new plain dimension and no new markers or units.
One honesty fix is recorded: the first draft typed thermal voltage
`V_T = kT/e` as `Energy` — energy over charge is a potential, so the
method moved to an associated function on `ElectricPotential`, where the
dimensional analysis caught what a value test could not.

**`AngularMomentum`, `MomentOfInertia` and `MassFlowRate` are not gaps
being closed but capabilities added to a boundary that was already
dimension-complete:** rotational mechanics had `Torque`, `AngularVelocity`
and `AngularAcceleration` but no inertia, no angular momentum and no mass
flow, so `L = I*omega`, `tau = I*alpha`, `E = I*omega^2/2` and
`mdot = rho*v*A` could not be stated over typed quantities. The additions
are two markers (`AngularMomentumSemantics` against action,
`MassFlowRateSemantics` against the damping coefficient — both share
their exponents with an existing concept, the MassDiffusivity precedent),
three dimension aliases, three quantity aliases, one new unit
(`KilogramSquareMeter`), and second `LinearUnit` readings on `JouleSecond`
(angular momentum) and `KilogramPerSecond` (mass flow). They group as new
Python classes through the generator's existing dimension grouping
(regenerated artifacts in the working tree, `check` green), register in
the binding's `SemanticTag` vocabulary (`ALL` 28→30), and are consumed
immediately by the laws they were added for (`quantity_laws/rotation.rs`,
4 tests; `mass_flow_is_density_times_velocity_times_area` in
`quantity_laws/fluid.rs`). No existing dimension changed meaning.

**`GravitationalConstant` + `StandardGravitationalParameter` are not gaps
being closed but capabilities added to a boundary that already had the
mass, length, and time axes:** `G` (`m³/kg/s²`, CODATA 2022 central value
with its 2.2e-5 uncertainty stated — a measured constant like the dalton
uncertainty, not an exact SI definition) and `μ = GM` (`m³/s²`) each get a
plain dimension alias, a quantity alias, and no new unit or marker. Both
group as new Python classes through the generator's existing grouping
(regenerated artifacts committed, `check` green) with no `SemanticTag`
registration. They are consumed immediately by the gravitation leaf
(`quantity_laws/gravitation.rs`, 10 tests: μ, escape/circular velocity,
Kepler period, √2 ratio, surface gravity, Schwarzschild, Hill, Roche,
free-fall). Two honesty notes. First, tests pin the composition against
the *same inputs* (`G·M`), not the published μ⊕: central-G times rounded
Earth mass sits 3.4e-5 above μ⊕, inside G's own uncertainty but outside any
honest absolute bound — the tests say so rather than pretending otherwise.
Second, one test caught my own hand-computed LEO period (5556 s) against
the implementation (5544 s): the implementation was right and the
reference was fixed, not the reverse.

**`MolarMass` and `ElectricDipoleMoment` are not gaps being closed but
capabilities added to boundaries that already had their axes:** chemistry
had amount, mass and molar concentration but no molar mass, so
`n = m/M` could not be stated over typed quantities; electromagnetism had
charge, length and field strength but no dipole moment, so `p = q·d` and
the perpendicular torque `|τ| = p·E` were unstatable. The additions are
two dimension aliases, two quantity aliases, two units (`KilogramPerMole`,
`CoulombMeter`), two law methods on each quantity, and two closed-form
tests (water molar mass round-trip; dipole moment and torque at exact
binary values). They group as new Python classes through the generator
(regenerated artifacts in the working tree, `check` green). No marker was
needed: neither dimension's exponents collide with an existing concept.
No existing dimension changed meaning.

**`DecayConstant` is not a gap being closed but a capability added to a
boundary that already had `Activity` and the becquerel:** the decay
constant (`1/s`, per-nucleus probability rate — neither cycle frequency
nor counted activity) gets a marker (`DecayConstantSemantics`, the
MassFlowRate precedent), a dimension alias, a quantity alias, and a
`SemanticTag` registration (`ALL` 30→31, name/from_name/tag impl). No new
unit (rates read in base units). It groups as a new Python class through
the generator's existing grouping (`check` green) and is consumed
immediately by the nuclear leaf (`quantity_laws/nuclear.rs`, 7 tests:
λ from t½, round-trip, mean life, e^(−λt) = 1/2 at t½, A = λN for a mole
of tritium, Bateman two-step, secular equilibrium). One honesty note: the
secular-equilibrium bound is 1e-5, not 1e-6 — the approximation itself
errs at λ₁/λ₂, so the test sits one order above the approximation floor.
Concurrent-lane note: this file's `DecayConstant` alias briefly existed
twice (an identical same-concept addition landed alongside mine with
different docs); the duplicate was removed and the workspace compiles
with a single definition — no behavior difference, the types were
identical.

## Deferred (documented boundary)

- Affine unit kinds and quantity kinds beyond the linear-unit slice.
- Integer and rational quantity storage.
- Formatting breadth beyond `UnitDisplay`.

Each is gated on a driving Atlas consumer; no consumer currently needs them, and each
becomes a backlog item when one does. The temperature slice of the first landed in
[#66](https://github.com/ryancinsight/aequitas/pull/66).

## uom gap analysis

[`uom` 0.38.0](https://docs.rs/uom/0.38.0/uom/) is the comparison baseline and
remains a development-only differential oracle.

| Capability | `uom` 0.38.0 | Aequitas 0.2 scope |
| --- | --- | --- |
| Compile-time dimensional analysis | Mature, broad implementation | Required; implemented through one generic dimension algebra |
| Type-level rational/integer powers | Integer exponents only; `sqrt`/`powi` hardcoded per quantity | `SqrtDimension`, `CbrtDimension`, and generic `PowDimension<P>` raise the dimension itself at the type level (`powi::<P2>` of `Length` is `Area`) |
| Composed units | One `Unit` type parameter per quantity, picked from generated markers | `Unit<D>` with `Product`, `Quotient` and integer `Power`: const-evaluated scale, allocation-free symbol, and no marker added to the catalog. The private named-marker bound requires `UnitDimension`, so a named unit cannot ship without its composition dimension |
| SI and non-SI breadth | Extensive | Deliberately limited to current Atlas consumers |
| Storage types | Closed macro-generated set of primitive, integer, rational, and complex types | Real quantities over Eunomia's `UnitScalar` implementations; complex phasors over `eunomia::Complex32`/`Complex64` |
| Atlas datatype SSOT | Uses `num-traits` storage contracts | Uses Eunomia directly; defines no scalar vocabulary |
| API variation | Generates storage-specific modules such as `si::f32` and `si::f64` | One `Quantity<T, D>` API with inferred or defaulted `T` |
| `no_std` | Supported | Supported |
| Affine units and quantity kinds | Supported | Not in the initial linear-unit slice |
| Formatting and serialization | Supported | `UnitDisplay` (unit-aware `Display`/`Debug`) and optional serde (canonical scalar) supported |
| Integer and rational storage | Supported | Outside the floating-point simulation boundary |

The architectural decision and source-level comparison are recorded in
[ADR 0001](docs/adr/0001-aequitas-quantity-law.md).

## Measured cost baseline (2026-09-21)

Release-mode probe over the binding's dimension seam, temporary and not
committed: a counting `GlobalAlloc` for the allocation columns, and a
deterministic loop with `black_box` for the time columns. Method limits: one
machine, one run per figure, and no statistical treatment -- read the numbers
as magnitudes, not as benchmarks. The run-to-run spread observed across the
three passes was 1.70-1.79 ns (`tag_multiply`), 296-315 ns (`read`) and
448-462 ns (`dimensioned`), so differences under ~5% are noise.

| Path | Rust heap allocations | Time |
| --- | --- | --- |
| `DimensionTag::multiply` | 0.000 /call | 1.7-1.8 ns/call |
| `consumer::read` (structural, 2 attribute lookups) | 0.000 /call (was 2.000) | 296-315 ns/call |
| `Dimensioned::<Length>::extract`, native quantity | 0.000 /call (was 2.000) | 448-462 ns/call |
| `units::by_tag` | 0.000 /call | 1.24 ns/call |
| the scan `Quantity::in_unit` performs | 0.000 /call | 7.56 ns/call |
| law crate `src/` | none -- no `Box`, `Vec`, `String` or `format!` | -- |

The allocation column was re-measured; the time column was not. A second probe
run took both read paths from 2.000 to 1.000 allocations per call -- an
allocation count does not depend on the build profile, unlike a timing -- and
reported 1080 -> 909 ns for `read` and 1274 -> 1097 ns for `Dimensioned` **in
the debug profile**, where the release figures in the table do not apply. A
third run, at the `abi3-py310` floor, took both to 0.000.

Conclusion: the boundary is where the money is, and it is the *structural read*
that spends it, not the scans around it. Both of its allocations are now gone,
the last one by moving the crate's floor to `abi3-py310` -- the lowest
stable-ABI level that exposes `PyUnicode_AsUTF8AndSize`, and so the lowest at
which the semantic marker's name can be borrowed instead of copied. The floor
and the code change were separated with a probe that held every other variable
fixed: `abi3-py310` with the name still extracted through `String` measured
**1.0000** allocations per call, and the same floor with the name borrowed
measured **0.0000**, so neither alone accounts for the result. The move also
fixes this crate's Python floor, which is now 3.10 rather than 3.8.
`AEQ-PY-READ-COST-2026-09-21` is closed; the scans are closed as not worth an
index, at under 3% of one `read` between them.

## Verified non-gaps (do not chase)

- **No imaginary SI dimension** — complex phasors carry one observable unit
  for real and quadrature components; `eunomia::Complex::i()` is a numerical
  imaginary unit, not a physical unit.
- **Surface tension ≠ energy-per-area** — semantically distinct quantities
  despite equal base exponents (ADR 0004); same for specific energy vs
  absorbed dose (ADR 0012) and reciprocal volume vs number density (alias).
- **Temperature difference is affine** — absolute minus absolute yields a
  difference; difference plus absolute yields absolute (ADR 0003).
- **ZST/transparent law** — dimension and unit markers are zero-sized;
  `Quantity<T, D>` has the size and alignment of `T`; proven by layout tests.
- **no_std** — the crate builds and checks with `--no-default-features`; the
  optional `serde` and `std` features are additive.
- **Linear tag lookups are not a cost** — measured 1.24 ns for `units::by_tag`
  and 7.56 ns for the scan `Quantity::in_unit` performs, against 296-315 ns for
  one structural read. Seven of the 81 quantities share the first axis, so the
  filter rejects almost every entry on one comparison; a sorted index or a hash
  would buy nothing and add a second ordering to keep in step with the
  generated inventory.
- **The two `fn`-pointer tables in `quantity::classes::model` are not
  removable indirection** — a `const` table cannot hold closures, and each
  entry is already a distinct monomorphized function per generated class, so
  the pointer is the table's representation, not an abstraction cost. The
  removable one was `DimensionTag::combine`'s operation parameter, now generic.
- **The binding has no `dyn`** — `crates/aequitas-python/src` contains no
  trait object; the generated class table is `&'static [Class]` of statically
  known functions.
- **The tag's exponent vector was removable, and pyo3's array extractor was
  not the way to do it** — unpacking the tag as `(Vec<i64>, String)` built a
  seven-element vector per read only to copy it into `[i8; AXES]` and drop it,
  and taking the two members as objects removes that allocation without changing
  what the protocol admits. `([i64; AXES], String)` is the shorter edit and was
  rejected: pyo3's array extractor goes through `PySequence_Check`, which would
  narrow the admitted input from *any iterable* to a sequence — silently, for a
  tag shape this crate does not produce but does accept.
  `read_rejects_a_malformed_tag` now pins both directions of the arity check
  (`exactly 7 exponents, got 9` as well as the short case) plus the
  out-of-range and unknown-semantics messages, so the diagnostics the rewrite
  had to preserve are asserted rather than assumed.
- **The read's last allocation was the Python floor, and the floor moved to
  `abi3-py310`** — the marker name is now borrowed through
  `PyStringMethods::to_str` rather than copied through `String`, which removes
  the call's last Rust heap allocation (measured 1.0000 -> 0.0000 per call).
  `to_str` is gated on `any(Py_3_10, not(Py_LIMITED_API))`, so it needs either
  a stable-ABI level of 3.10 — where `PyUnicode_AsUTF8AndSize` entered the
  limited API, per pyo3's own comment on that method — or no limited API at
  all. `abi3-py310` was chosen over dropping abi3 because it keeps one wheel
  per platform: the release matrix stays 4 platforms x 2 abi, where a non-abi3
  build needs a wheel per interpreter version and still cannot serve
  free-threaded CPython before `abi3t`. The cost is Python 3.8 (end of life
  2024-10) and 3.9 (end of life 2025-10), and parity with `kwavers-python`,
  which still publishes the 3.8 floor; `requires-python`, the classifiers, and
  the two "GIL build from 3.8" comments moved with it. The three routes that
  would have kept 3.8 stay refuted rather than untried: `to_cow` and
  `to_string_lossy` fall back to an owned copy under the limited API, which
  copies *twice*; `PartialEq<str> for Bound<PyString>` routes through `to_cow()`
  below 3.13, so comparing the eleven candidate names would convert the string
  up to eleven times, each conversion allocating a Python bytes object —
  strictly worse than the one `String` it replaces; and a cached Python
  name-to-marker mapping needs a static holding interpreter-bound objects,
  which this crate's free-threaded build turns into a correctness question
  rather than a saving.
- **The name-to-marker resolution has one owner** — it used to be a scan of
  `SemanticTag::ALL` written out in the consumer *and* again in the test that
  certifies the vocabulary. It is now `SemanticTag::from_name`, beside
  `name()` in the file that owns the wire names, so a renamed variant moves one
  mapping in one place; the round-trip test proves the bijection through it
  rather than reproducing it, and it resolves by `match` on the read path
  instead of comparing every earlier name first.
- **Two law-crate source files are pinned by the generator, not by taste** —
  `scripts/generate-surface.py`'s `collect_quantities` reads *only*
  `src/systems/si/quantities.rs`, and returns `(alias, dimension)` pairs **in
  source order**; splitting it into leaves would empty the generator's input
  (`SystemExit`, "no quantity aliases matched") and reordering it would
  silently reorder the generated inventory. `collect_dimension_types` reads
  *only* `src/systems/si/dimensions.rs` in the same way. Unit files are the
  opposite and may be split freely: `collect_units` and `collect_affine_units`
  glob `src/systems/si/units/**/*.rs` recursively and sort the markers they
  find, so unit-leaf boundaries and file order do not reach the artifact.
  Evidence: `python scripts/generate-surface.py check` reports all four
  artifacts `current` after a production-side split.
- **`src/systems/si/units/scaled.rs` (226 lines) is not a split candidate** —
  it is 23 markers of one shape (doc comment, zero-sized struct, `Sealed`,
  `LinearUnit` impl), under the 500-line target, and the sibling
  `units/derived/` leaves do not encode a domain taxonomy a split could follow
  consistently: `MolePerCubicMeter` sits in `kinematics.rs`, while
  `KilogramPerCubicMeter`, `Watt` and `SquareMeterPerSecond` sit in
  `thermal.rs` and `PerMeter`, `SquareMeter` and `SquareMeterPerKilogram` in
  `geometry.rs`. A "by domain" split would either propagate those placements or
  introduce a second taxonomy inside one directory; a homogeneous list is
  cheaper to read than either, and `AEQ-STRUCTURE-002` already made the
  domain-leaf decision for the implementations that carry behaviour.

## Current verified state (2026-08-12)

- Strict all-targets check: pass (warning-denied).
- Nextest: 59/59 (default features) at the provider head; all-feature gate
  re-verified in the Atlas foundation gate sweep.
- Doctests and rustdoc: pass; `cargo deny check`: clean.
- No `TODO`/`FIXME`/`unimplemented!` markers remain in `src/`.

The 59/59 above is a default-feature count from an older head and understates
the workspace; superseded on that axis by the snapshot below.

## Current verified state (2026-09-21)

- Nextest: 239/239 (workspace, all features), 0 skipped, for the content this
  branch commits -- unchanged across the three leaf splits, each of which
  preserves its declaration set. The structural-read change is verified on the
  binding crate alone (92/92, up from 89 by the three malformed-tag cases that
  came with it), because this checkout concurrently held unrelated uncommitted
  work whose tests are no part of this record. That work is additive to
  `src/systems/si/units/**` -- 445 insertions across ten files, no deletions --
  so the `units/derived/` domain taxonomy the law-crate leaves mirror is
  unchanged by it.
- Formatting, all-targets all-feature Clippy with `-D warnings`, doctests (28
  passed, 2 ignored) and `cargo doc` with `RUSTDOCFLAGS=-D warnings`: pass.
- `cargo check --no-default-features`: pass. Largest file in the law crate:
  231 lines (`tests/integer_powers.rs`), down from 439
  (`tests/dimension_laws.rs`); no file exceeds 500, and the member's largest
  file remains the generated binding `units/inventory.rs` at 278.
- Production leaves added in the binding increment:
  `tag/{model,algebra,error}` and `quantity/{model,construct,inspect,wire}`;
  `quantity/mod.rs` names the four seams so a reader knows which leaf answers
  which question.
- Leaves added in the law-crate increment: seven domain leaves under
  `tests/dimension_laws/`, the three complex-valued identities consolidated
  into the existing `complex.rs`, and `quantity/arithmetic/{additive,affine}.rs`
  separating the dimension-generic kernel from the affine temperature laws.
  The aggregate file is now module wiring, so the 40 identities still compile
  as one binary and no test count moves.
- **The Python side is verified rather than deferred.** The `Python bindings`
  job's own commands were reproduced in a project-local venv: `maturin build`
  produced `aequitas_python-0.1.0-cp310-abi3-win_amd64.whl` and
  `pytest tests -q` reported **2365 passed, 1 skipped**, the skip being
  `test_free_threading.py:25: a GIL build has no GIL to keep off` -- the case
  the job's 3.14t cell covers. `mypy` was installed too, so the stub-checking
  tests ran rather than skipping. Three deviations, stated rather than glossed:
  the wheel is a debug build, the interpreter is conda CPython 3.13.12 rather
  than the job's 3.12, and `--locked` cannot be used inside the stack because
  the Atlas overlay wants to rewrite `Cargo.lock` (restored byte-for-byte
  afterwards). This is the record's only Python-visible evidence, and it is
  what closes the production-leaf split's method-registration risk, which no
  Rust test covers. The wheel was rebuilt at the `abi3-py310` floor and the
  suite re-run unchanged (same 2365 passed, 1 skipped) after the floor moved,
  and maturin tags the new wheel `cp310-abi3` ("Built wheel for abi3 Python ≥
  3.10"), so the figures above are the ones this crate now publishes.
- **Supply-chain is verified**, which it was not before this snapshot:
  `cargo deny check` reports advisories, bans, licenses and sources all ok.
  Its one `unmatched-source` warning is the overlay artifact the earlier
  isolated audit predicted -- Eunomia resolves to a local tree, so `allow-git`
  matches nothing -- and it also reports an informational duplicate `syn`
  (2.0.119 through `eunomia-derive`, 3.0.4 through `bytemuck_derive`).
- **The locked graph is verified**: `python scripts/lockfile.py --check`
  resolves `Cargo.lock` under `--locked` with two first-party git sources,
  which is the check the `Lockfile integrity` job runs.
- Not evidenced here: the hosted runs themselves. At the time of writing this
  repo had six runs queued and none in progress, so no `verify`, `Python
  bindings` or `supply-chain` job had started on this branch; the local checks
  above are the substitutes, and one hosted run did complete green earlier
  (`Deploy mdBook`).
