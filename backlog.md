# Aequitas backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

<a id="aequitas-stable-qualification"></a>
## AEQUITAS-STABLE-QUALIFICATION — qualify the core quantity and unit contracts [major]

- status: todo; priority: verification; milestone: M-1.0; basis: `4bacac3`.
- Owner: core maintainers. The active delivery target is **aequitas 0.6.0**. The provider sprint oracle is on the 0.6.0 item below; see [review evidence](gap_audit.md#second-pass-release-audit) and [milestone exits](backlog/milestones.md).
- [patch] **0.5.x maintenance / 0.5.1 checkpoint.** The published 0.5.0 power operation loses exponent bits above the scalar backend’s signed-32-bit range. First repair the value/dimension disagreement across the accepted input domain. Target 0.5.1 on the maintenance line if callers remain compatible. Carry the regression to 0.6.0. Main already exports new dimension and unit APIs.
- [minor] **0.6.0 provider.** Once the power regression passes, ship exact exponent reflection and qualify native dimension products, quotients, powers and exact roots alongside existing typenum callers. Include the merged metric unit additions and decimal-scale fixes. Publish and verify the provider before either adapter adopts it. Sprint oracle: compare the exported API with registry 0.5.0, compile native and existing Typenum callers, prove products/quotients/powers/roots and scalar laws, then run package, SemVer and external consumer gates on one immutable candidate. This additive scope does not remove the published Typenum contract; the separate breaking migration is [AEQ-TYPENUM-REMOVAL-001](#AEQ-TYPENUM-REMOVAL-001) and [ADR 0024](docs/adr/0024-typenum-removal-migration.md).
- Core power oracle: compile released generic `Integer` and `PowDimension` callers; cover zero, one, both signs, i32 endpoints and neighbors, full native sign/magnitude bits, and include a base adjacent to 1 whose wide power uses an exponent outside signed i32, remains finite, and is compared with an independent high-precision reference using a justified rounding bound. Preserve the released caller contract or record the 0.6 migration.
- [major] **1.0.0-alpha.1 → beta.1 → rc.1 → 1.0.0.** At alpha inventory the supported surface and exercise real callers. Freeze at beta, allow critical fixes at RC and rerun the exact candidate before promotion. The core owner applies [ADR 0020](docs/adr/0020-release-scope-1-0.md) and the [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json).
- [patch] **Workspace version alignment.** Shared type dependencies have one declaration each. Publishable sibling dependencies carry registry requirements. Lockfile repairs install only validated candidates. PR, main and weekly checks prepare reviewable corrections for lock and generated binding drift. PR and release workflows discover SemVer packages from the locked workspace. Verify the PR-event SemVer verdict on the final head and registry consumer identity at each package release. [Conformance evidence](gap_audit.md#workspace-version-conformance)
- [patch] Close the [conformance guard](#AEQ-CONFORMANCE-GUARD-001) before core stable. The Python wheel, proof-tool decision and third-party recurseml verdict retain their M-ecosystem owners.

<a id="AEQ-TYPENUM-REMOVAL-001"></a>
## AEQ-TYPENUM-REMOVAL-001 — Migrate every dimension caller to native exponents [major]

- status: todo; priority: architecture; milestone: M-1.0; needs: aequitas-stable-qualification
- basis: `4a3dd1d`; current source is [Aequitas main](https://github.com/ryancinsight/aequitas/tree/4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3), while the published contract is [aequitas 0.5.0](https://crates.io/api/v1/crates/aequitas/0.5.0). Atlas main `90750c9a` records landed Electra gitlink `b17666d830a6e36337ff692e75d5f791e130ac29` and Kwavers gitlink `6e126dc57a7d6fb41ff42d6b5ea7ca7e1ecb79f4`; fetched member defaults are Electra `c0308d06b6afebe87b935f99b0d4628532768ea2` and Kwavers `e2acdad92c539858b0f7263221437db06e55165c`.
- scope: `src/dimension/`, `src/quantity/`, `src/unit/`, `src/systems/si/`, `crates/aequitas-python/`, `crates/aequitas-runtime/`, and all registered consumers.
- outcome: remove the production Typenum dependency from the provider and every first-party consumer while preserving typed dimension and quantity semantics through `DimensionExponent`.
- acceptance: `cargo metadata --locked --format-version 1` and `cargo tree --locked -e normal,build --invert typenum` show no production Typenum edge in Aequitas or registered consumers; run the same checks against the landed Atlas gitlinks `b17666d830a6e36337ff692e75d5f791e130ac29` and `6e126dc57a7d6fb41ff42d6b5ea7ca7e1ecb79f4`, then against fetched member defaults when selecting the migration set.
- acceptance: `cargo semver-checks check-release --baseline-rev 4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3 --package aequitas` records the development break; only after additive 0.6.0 publishes, `cargo semver-checks check-release --baseline-version 0.6.0 --package aequitas` records the release break. Consumer builds and contract tests pass against the selected immutable provider revision. Electra’s full `python scripts/check-dependencies.py --strict-transitive` gate remains separate: removing Typenum removes one inherited edge but cannot by itself make the remaining closure green.
- next step: inventory each Typenum import and public bound, split dependency-ordered provider/consumer slices, and record the selected immutable release baseline before source edits.
- handoff: [ADR 0024](docs/adr/0024-typenum-removal-migration.md); the current 0.6.0 provider remains additive and continues to qualify existing Typenum callers.

<a id="aeq-companion-qualification"></a>
## AEQ-COMPANION-QUALIFICATION — qualify the runtime and Python adapter independently [major]

- status: todo; priority: verification; milestone: M-companions; needs: verified registry core for each target line. Owners: runtime and Python maintainers respectively.
- [minor] **Runtime 0.1.0 → 0.2.0.** Preserve the [published 0.1.0 receipt](gap_audit.md#runtime-010-fractional-si-exponents-minor). Keep main’s exponent implementation and reapply the runtime consumer changes from [#185](https://github.com/ryancinsight/aequitas/pull/185) against the released 0.6 provider. Exchange a registry pressure quantity with Kwavers and verify exact SI exponents through both derivative paths.
- [minor] **Python adapter 0.1.0 → 0.2.0.** First close the confirmed static-tag collision at length exponent 256 and preserve the protocol-v1 signed-byte range and semantic identity. Adopt registry core 0.6, qualify the metric and Fahrenheit spellings, and verify the protocol consumed by Kwavers. Cargo and wheel versions derive from the binding manifest. Each registry needs its own receipt.
- [major] **Each adapter: 1.0.0-alpha.1 → beta.1 → rc.1 → 1.0.0.** Exercise candidate core versions explicitly during prerelease. Publish stable core first, then qualify each adapter against registry core 1.0. A companion can remain on 0.x while its own exits are open. The [release rehearsal and defect evidence](gap_audit.md#second-pass-release-audit) distinguish local candidate tests from registry acceptance. The [wheel publication item](#AEQ-PY-BINDING-001) tracks PyPI independently.

<a id="AEQ-CONFORMANCE-GUARD-001"></a>
## AEQ-CONFORMANCE-GUARD-001 — Fail a member PR that raises a conformance debt class [patch]

- status: todo; priority: verification; needs: none
- basis: a55971204a5c6e1fdd22de5636927272d6415c8e
- scope: `.github/workflows/ci.yml`, the `main` required status checks
- outcome: a PR that raises an `aequitas` debt class above its Atlas baseline row fails a required check; one that raises nothing passes.
  `ci.yml:33-45` omits `conformance-guard.yml`; `missing_deny_docs` rose 0 to 1 until `0d0efbe91de676f991451de50e200984aaa46f65`.
- acceptance: `ci.yml` calls `ryancinsight/atlas/.github/workflows/conformance-guard.yml@<full SHA>` with `atlas-ref` equal to it and `member: aequitas`; at the
  delivering PR's head, after `git -C <atlas> fetch origin`, `<SHA>` equals `git -C <atlas> rev-parse origin/main` (pins `4cb1fe2f560c47aee89ab8a783a8d8c80a12ccd9`
  and `3d480848872a` are rejected); `gh api repos/ryancinsight/aequitas/branches/main/protection --jq .required_status_checks.contexts` lists its context (today
  `verify`, `Python bindings`, `supply-chain`, `Lockfile integrity / Lockfile integrity`, `Python bindings (free-threaded)`); probe branches that remove
  `#![deny(missing_docs)]` from one crate or add a board item with status and priority but no `milestone:` fail it; an unmodified branch passes.
- next step: add the job beside `lockfile` at the current Atlas `main` commit, then require its context.
- milestone: M-1.0

<a id="AEQ-LEAN-SPIKE-001"></a>
## AEQ-LEAN-SPIKE-001 — Decide a machine-checked proof tool for numeric laws [patch]

- status: blocked; priority: verification; needs: none
- basis: 64898d22720ad88437f464c82d6ef0a52e15a801
- scope: a throwaway pilot outside the repository; `docs/adr/` for the result
- outcome: a Proposed ADR names the tool that carries a machine-checked numeric law (Verus, SMT proofs of
  Rust, or Aeneas, Rust to Lean 4) with its coverage, CI cost and install footprint on dev hosts. The type
  system checks dimensional consistency (`src/dimension/`); value identities are only runtime-tested.
- acceptance: the pilot states and proves one law in the chosen tool and records what it covers: the
  typenum projections, the external `FloatElement::powf`, and the `Quantity` wrappers.
- blocker: either toolchain adds a proof dependency to dev hosts and CI; the owner approves before any install.
- re-open trigger: the owner names a tool, or declines proof tooling and the gap is recorded as accepted.
- next step: draft the Proposed ADR with the recommended tool once the owner answers.
- milestone: M-ecosystem (owner-gated; does not gate 1.0 per ADR 0020).

<a id="AEQ-PY-BINDING-001"></a>
## AEQ-PY-BINDING-001 — Publish the quantity surface as a Python wheel [minor]

- status: blocked; priority: feature; needs: none
- basis: 64898d22720ad88437f464c82d6ef0a52e15a801
- scope: `crates/aequitas-python/`, `.github/workflows/python-release.yml`
- outcome: `aequitas-python` (import package `pyaequitas`) is on PyPI with every SI quantity and unit, usable from
  `kwavers-python` ([ADR 0016](docs/adr/0016-python-quantity-binding.md)); the wheel pipeline is delivered (#72, `d81c9fb`).
- acceptance: every exported dimension round-trips against `Quantity::in_unit`; semantic normalization matches `MultiplyDimension`/`DivideDimension`;
  codegen regenerate-and-diff is clean; `pytest` is green against the built wheel; the `published` job installs the released wheel back.
- blocker: the PyPI trusted publisher is not registered (project `aequitas-python`, owner `ryancinsight`,
  repo `aequitas`, workflow `python-release.yml`, environment `pypi`); `pypi.org/pypi/aequitas-python/json` was 404 on 2026-11-13.
- re-open trigger: the publisher is registered.
- next step: under release authority, verify trusted publishing and tag the tested binding version as `aequitas-python-v<version>`.
- milestone: M-ecosystem (owner-gated; does not gate 1.0 per ADR 0020).
