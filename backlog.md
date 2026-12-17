# Aequitas backlog

## Core 0.12.0 · unit typing

- [x] [minor] Affine `Position` versus `Length` (#212).
- [x] [minor] Tagged dimensionless groups and bounded `VolumeFraction` (#232).
- [x] [minor] Attenuation coefficient, Np/m and dB/cm (#246).
- [x] [minor] Absolute and gauge pressure (#230).
- [x] [minor, breaking] Tagged `KinematicViscosity`, `ShearRate`, turbulent
  kinetic energy, kinematic pressure and dissipation (#231).
- [x] [minor] Calendar elapsed time, `Calibration`, `SampleRate`. Instant stays
  in horae (#248).
- [x] [minor] `Byte` and exact integer information counts (#223).
- [x] [minor] Decadic and napierian molar attenuation (#247).
- [x] [minor] Body-mass-normalised dose rate (#242).
- [x] [minor] Amplitude spectral density of a power spectral density (#256).
- [ ] Publish 0.12.0 and retag downstream issues. Not part of this change.

## Core 0.10.1 · semantic quantities

- [x] [patch] `FirstOrderRateConstant`, with a lossless bridge to
  `DecayConstant` and one shared first-order kernel (#259).
- [x] [patch] `MicroamperePerSquareCentimeter` for membrane current
  density (#252).
- [x] [patch] `ApparentPower` sharing `VoltAmpere`, which now takes prefixes
  (#221).
- [x] [patch] `AngularWavenumber` with the 2π wavenumber bridge (#257).
- [x] [patch] `ElasticModulus` with explicit pressure bridges (#241).
- [ ] [patch] Retype Panacea PK constants, Kwavers membrane currents and
  Proteus moduli once 0.10.1 is published.

## Core 0.10.0 · law typing

- [x] [minor] Semantic-tag additivity (#213).
- [x] [minor] `decayed` takes `DecayConstant`; dimensionally closed
  inverse-square laws; deprecate `inverse_square` (#255).
- [x] [minor] Density-based `roche_limit` (#214).
- [ ] [minor] Move dependents from `^0.9` to `^0.10` and off the deprecated
  `inverse_square`.

## Core 0.9.3 · composed decade scales

- [x] [patch] Single-rounding scales for products, powers and quotients of
  decade units (#217).

## Core 0.9.2 · law numerics

- [x] [patch] IEEE sqrt, Bateman `expm1`, binary32 atomic constants, exact c₀,
  documented NaN domains (#218, #260, #216, #222, #215).

## Core 0.9.1 · reaction-order coefficients

- [x] [patch] Second- and third-order mass-action coefficients and units (#208).

## Core 0.9.0 · catalytic turnover

- [x] [minor] Separate enzyme turnover from sampling frequency for
  [Panacea #55](https://github.com/ryancinsight/panacea/issues/55).
- [ ] [patch] Confirm registry receipt and exercise the released quantity in
  Panacea. Runtime and Python retain independent release schedules.

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

<a id="aequitas-stable-qualification"></a>
## AEQUITAS-STABLE-QUALIFICATION — qualify the core quantity and unit contracts [major]

- status: todo; priority: verification; milestone: M-1.0; basis: `4bacac3`.
- Owner: core maintainers. The active delivery target is **aequitas 1.0.0**. The provider sprint oracle is on the 1.0.0 item below; see [review evidence](gap_audit.md#second-pass-release-audit) and [milestone exits](backlog/milestones.md).
- [patch] **0.5.x maintenance / 0.5.1 checkpoint.** The published 0.5.0 power operation loses exponent bits above the scalar backend’s signed-32-bit range. First repair the value/dimension disagreement across the accepted input domain. Target 0.5.1 on the maintenance line if callers remain compatible. Carry the regression to 0.6.0. Main already exports new dimension and unit APIs.
- [minor] **0.6.0 provider.** Once the power regression passes, ship exact exponent reflection and qualify native dimension products, quotients, powers and exact roots alongside existing typenum callers. Include the merged metric unit additions and decimal-scale fixes. Publish and verify the provider before either adapter adopts it. Sprint oracle: compare the exported API with registry 0.5.0, compile native and existing Typenum callers, prove products/quotients/powers/roots and scalar laws, then run package, SemVer and external consumer gates on one immutable candidate.
- Core power oracle: compile released generic `Integer` and `PowDimension` callers; cover zero, one, both signs, i32 endpoints and neighbors, full native sign/magnitude bits, and include a base adjacent to 1 whose wide power uses an exponent outside signed i32, remains finite, and is compared with an independent high-precision reference using a justified rounding bound. Preserve the released caller contract or record the 0.6 migration.
- [major] **1.0.0-alpha.1 → beta.1 → rc.1 → 1.0.0.** At alpha inventory the supported surface and exercise real callers. Freeze at beta, allow critical fixes at RC and rerun the exact candidate before promotion. The core owner applies [ADR 0020](docs/adr/0020-release-scope-1-0.md) and the [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json).
- [patch] **Workspace version alignment.** Shared type dependencies have one declaration each. Publishable sibling dependencies carry registry requirements. Lockfile repairs install only validated candidates. PR, main and weekly checks prepare reviewable corrections for lock and generated binding drift. PR and release workflows discover SemVer packages from the locked workspace. Verify the PR-event SemVer verdict on the final head and registry consumer identity at each package release. [Conformance evidence](gap_audit.md#workspace-version-conformance)
- [patch] The Python wheel, proof-tool decision and third-party recurseml verdict retain their M-ecosystem owners.

<a id="aeq-companion-qualification"></a>
## AEQ-COMPANION-QUALIFICATION — qualify the runtime and Python adapter independently [major]

- status: todo; priority: verification; milestone: M-companions; needs: verified registry core for each target line. Owners: runtime and Python maintainers respectively.
- [minor] **Runtime 0.1.0 → 0.2.0.** Preserve the [published 0.1.0 receipt](gap_audit.md#runtime-010-fractional-si-exponents-minor). Keep main’s exponent implementation and reapply the runtime consumer changes from [#185](https://github.com/ryancinsight/aequitas/pull/185) against the released 0.6 provider. Exchange a registry pressure quantity with Kwavers and verify exact SI exponents through both derivative paths.
- [minor] **Python adapter 0.2.0 → 0.3.0.** First close the confirmed static-tag collision at length exponent 256 and preserve the protocol-v1 signed-byte range and semantic identity. 0.2.0 shipped from main against core 0.6; this 0.3.0 release carries the wire-range fix and the non-exhaustive semantic inventory against registry core 0.6.0. Qualify the metric and Fahrenheit spellings and verify the protocol consumed by Kwavers. Cargo and wheel versions derive from the binding manifest. Each registry needs its own receipt.
- [major] **Each adapter: 1.0.0-alpha.1 → beta.1 → rc.1 → 1.0.0.** Exercise candidate core versions explicitly during prerelease. Publish stable core first, then qualify each adapter against registry core 1.0. A companion can remain on 0.x while its own exits are open. The [release rehearsal and defect evidence](gap_audit.md#second-pass-release-audit) distinguish local candidate tests from registry acceptance. The [wheel publication item](#AEQ-PY-BINDING-001) tracks PyPI independently.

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
- next step: verify trusted publishing and publish a GitHub release at `pypi-aequitas-python-v<version>` on the tested main revision; the automatic crate tag does not trigger PyPI.
- milestone: M-ecosystem (owner-gated; does not gate 1.0 per ADR 0020).

### Tyche physical coordinate provider release cohort (#225 / #226)

- 2026-12-07: Reconciled #226 pre-slice head passed 453 native tests, including six coordinate wire regressions. [Informational SemVer log](https://github.com/ryancinsight/aequitas/actions/runs/47949002722/job/147082325776) reports `enum_missing` and `trait_missing` for the adapter's `tag::SemanticTag` and `tag::TaggedSemantics` after relocation; the workflow continued despite cargo-semver-checks exit 100. Do not treat the green workflow as a release verdict. The provider and both adapters already have published 0.6.0/0.2.0/0.4.0 release tags. Candidate cohort 0.7.0/0.3.0/0.5.0 reflects new public coordinate functionality, the relocated adapter API and shared provider type identity. An external Rust test checks the adapter/provider type and trait identity and all 34 literal protocol names, preserving the 31 historical names in order. Full exact-head native, SemVer, package and external consumer qualification and provider-first publication remain required. No gate waived and no registry release claimed. Coordinate Tyche #208 repin and consumer migration only after the new provider is qualified.

- Release preflight: reviewed #226 pre-slice head CI: 455/455 native tests and all three informational SemVer comparisons succeeded ([native](https://github.com/ryancinsight/aequitas/actions/runs/47957993036/job/147112760277), [SemVer](https://github.com/ryancinsight/aequitas/actions/runs/47957993036/job/147113220114)). The blocking registry comparison was skipped. The concurrent [Windows package receipt](https://github.com/ryancinsight/aequitas/pull/226#issuecomment-7503262469) is useful but was overlay/unlocked for the core; adapter Cargo rehearsal requires the core registry release first. The version-changing PR preflight reuses the existing blocking registry workflow and separately builds the exact clean Core archive with `--locked`, checks archived Git identity, and runs the coordinate example against that extracted package with isolated Cargo home/target at Rust 1.95.0. No publication or adapter qualification claim; review-budget owner acceptance and actual provider-first registry receipts remain required. Native execution of the new preflight is pending.

- #225 integration correction: merged main `05eea9c1753dd4ce31512dce431018ff0d5ae217` fails [native CI](https://github.com/ryancinsight/aequitas/actions/runs/47983599701/job/147198526457) with E0599 because the coordinate decoder refers to `SemanticTag::MAX_NAME_LEN`, which was lost in the re-slice. Restore the previously qualified vocabulary-derived constant and add an independent 55/56-byte framing regression (22-byte longest name, truncated unknown name and empty name). No wire, package version or allocation change. Native exact-head, downstream and registry qualification remain required.

- 2026-12-08: #238 merged at `11c84427e7026e2daadef5cc1408f58e3b0c33c9` after [native 456/456 including seven coordinate-wire cases](https://github.com/ryancinsight/aequitas/actions/runs/47985908429/job/147206184599), Python, lock, supply chain and conformance. [Informational SemVer](https://github.com/ryancinsight/aequitas/actions/runs/47985908429/job/147207156769) could not build the two adapter baselines on broken main; do not count that as release acceptance. The actually published 0.7.0 Core at `d97d2e42a4e257c639e278aa265430736e02c2e9` has an exhaustive four-variant CoordinateWireError and no decode; the complete contract adds three variants and non_exhaustive. Select Core 0.8.0, not a compatible patch. Keep adapter versions unchanged until Core registry install is independently verified; the workspace adapters build against the new Core but are not release candidates yet. Require exact-head blocking registry SemVer and locked archive consumer exercising actual decode (including affine, inch, HU, and 55/56-byte boundary), then actual registry install and Tyche #208 handoff. No release gate waived.
