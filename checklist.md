# Active sprint target — aequitas 0.6.0

The [backlog](backlog.md#aequitas-stable-qualification) owns release scope. This checklist owns sprint exits. A checked box records evidence for the revision named. Each package owner closes a release against its own archive and consumer. Version numbers below are targets.

## Foundation — qualify the 0.5.x baseline

- [x] [patch] Record the three active registry versions, merged proposals, provider dependency in #185 and current workspace results. [December 2 audit](gap_audit.md#december-2026-sprint-baseline)
- [x] [patch] Exercise published core 0.5.0 on Rust 1.95 with defaults enabled and disabled. Require one Eunomia identity, the 10 K / 18 °F subtraction result and compiler rejection of absolute addition. This closes the baseline evidence for the planned 0.5.1 checkpoint. [Results](gap_audit.md#december-2026-sprint-baseline)
- [ ] [patch] If a 0.5.x correction is selected, isolate it from the 0.6 API additions, reproduce the defect on 0.5.0 and close the common release gates against that archive before publishing 0.5.1.

## Execution — core 0.6.0 provider

- [ ] [minor] First compare the exported API with registry 0.5.0. Compile existing typenum-based callers and an external caller of the sealed `DimensionExponent` visitor. Check sign and magnitude bits for zero and ±2¹²⁸ without machine-integer narrowing.
- [ ] [minor] Prove type equality for products, quotients, integer powers and divisible square/cube roots on native and typenum dimensions. Require compile failures for inexact roots. Verify quantity layout and compare optimized instructions for the [typed and raw velocity functions](tests/codegen_equivalence.rs) on the same target.
- [ ] [minor] Check scalar and dimension laws, affine temperature, semantic markers and composed units. Compare values with [uom](tests/uom_differential.rs) where the quantities agree. Compare decimal scale bits with an independently parsed decimal at the [documented bounds](docs/adr/0018-unit-composition.md) and exercise adjacent representable inputs.
- [ ] [minor] Review the public contract and document any pre-1.0 break and migration before versioning. Align the core manifest, lock and changelog. Stage adapter dependency updates on their own release lines: an existing 0.5 requirement cannot select 0.6. Verify a separately packaged candidate and run the common gates. After authorized publication, compile the reflection caller from crates.io before unblocking the adapters.

## Execution — two independent 0.2.0 adapter sprints

| Package and dependency | Exit |
| --- | --- |
| aequitas-runtime 0.2.0, after core 0.6.0 | [ ] [minor] Reconcile #185 with current main. Replace the Git pin and private typenum decoder with the published provider API. Pass a registry `Pressure` into `RuntimeQuantity::from` in a clean consumer. Reflect native and legacy ±2¹²⁸ without truncation. |
| Runtime numerical contract | [ ] [minor] For pressure divided by time to power ½, require axes (−1, 1, −5/2, 0, 0, 0, 0) and exact recovery after multiplication. Distinguish rational ⅓ from its binary approximation, include subnormals and reject a zero denominator and nonfinite orders. Run Kwavers causal and spectral derivative tests with the candidate and again against the published runtime. |
| aequitas-python 0.2.0, after core 0.6.0 | [ ] [minor] Regenerate the unit inventory and stubs, build and install wheels on standard and free-threaded CPython, then run pytest and the supported typing checks. Verify 1 cm³ = 1 mL, 32 °F absolute = 0 °C and 18 °F interval = 10 K. Reject a volume spelling for area. |
| Python consumer contract | [ ] [minor] Exercise the registry Rust adapter and installed Python package with a real Kwavers consumer. Accept a length, reject time in the same field and verify the canonical value. Resolve one core version for exchanged quantities. Record the crates.io receipt independently of owner-gated [PyPI delivery](backlog.md#AEQ-PY-BINDING-001). |

## Closure — independently promote core, runtime and Python to 1.0.0

| Version | Core exit | Runtime exit | Python adapter exit |
| --- | --- | --- | --- |
| 1.0.0-alpha.1 | [ ] [major] Inventory supported traits, exponent witnesses, quantity layout, units, features and MSRV. Decide which native and typenum caller contracts become stable. | [ ] [major] Test an explicit core prerelease dependency with exact reflection, scalar/buffer ownership and the Kwavers derivative consumer. | [ ] [major] Test an explicit core prerelease with generated classes, stubs, semantic wire tags and a downstream extension. Document supported Python and ABI versions. |
| 1.0.0-beta.1 | [ ] [major] Freeze the reviewed Rust surface under ADR 0020. Close known correctness gaps and the [required conformance check](backlog.md#AEQ-CONFORMANCE-GUARD-001). | [ ] [major] Freeze exponent construction, invalid-input behavior, seven-axis order and one-way reflection. Run release gates against the chosen core beta. | [ ] [major] Freeze Rust protocol reading, Python conversions and exception behavior. Pass registry-adapter and installed-wheel compatibility on the chosen core beta. |
| 1.0.0-rc.1 | [ ] [major] Limit changes to critical fixes. Run the full matrix below, independent numeric oracles and external consumers on the exact RC. Record revision, checks, archive and outstanding issues. | [ ] [major] Repeat exact rational properties and both downstream derivative paths with the selected core RC. | [ ] [major] Repeat protocol, stub, wheel and downstream tests with the selected core RC. |
| 1.0.0 | [ ] [major] Obtain release authority, rerun gates on the final tree, verify the registry archive and default-on/off consumers. | [ ] [major] After core 1.0 is available, replace prerelease requirements, run the final gates, then verify the independently authorized archive with Kwavers. | [ ] [major] After core 1.0 is available, retest and verify the authorized crates.io adapter. Close PyPI delivery only after the released wheel installs and passes protocol checks. |

If a frozen contract changes, document the migration, obtain the applicable ADR sign-off and qualify a new candidate. A newer RC repeats the affected consumer runs. Core stable follows its own [milestone](backlog/milestones.md#M-1.0).

## Common gates for each release candidate

- [ ] [patch] On the pinned toolchain run formatting, locked workspace metadata, strict all-target/all-feature Clippy, Nextest, doctests, warning-denied rustdoc and supply-chain checks. Exercise core with and without defaults and with optional serde, runtime with an allocator and no std, and the declared MSRV in an external caller.
- [ ] [patch] Run cargo-semver-checks for **each changing Rust package** against its previous published baseline. Add runtime to the automated package coverage before its next release. Compare prerelease promotions against the frozen API too. Inspect Python stubs and protocol behavior separately.
- [ ] [patch] Verify the normalized package, synchronized versions and changelog, required CI on the exact tree, and the provider-first release order. After each authorized publication, compare the downloaded SHA-256 with the sparse index, inspect archive source and resolve a fresh consumer outside the workspace without path or Git overrides. Record separate wheel installation evidence for any PyPI release.
