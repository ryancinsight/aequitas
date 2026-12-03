# ADR 0024: Remove Typenum from the published dimension contract

## Status

Proposed — 2026-12-02. Mandated by
[AEQ-TYPENUM-REMOVAL-001](../../backlog.md#AEQ-TYPENUM-REMOVAL-001).

## Context

Aequitas main at [`4a3dd1d`](https://github.com/ryancinsight/aequitas/tree/4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3)
contains native `DimensionExponent` algebra, but core 0.5.0 still publishes
Typenum-backed dimension, quantity, unit-power and SI contracts. The downstream
Python and runtime adapters in this workspace expose additional consumers; they
are not artifacts published by the core 0.5.0 registry package. The 0.6.0
roadmap deliberately qualifies native operations alongside those existing
callers. The published baseline is
[`aequitas 0.5.0`](https://crates.io/api/v1/crates/aequitas/0.5.0); current
Atlas main [`90750c9a`](https://github.com/ryancinsight/atlas/tree/90750c9a)
lands Electra at
[`b17666d`](https://github.com/ryancinsight/electra/tree/b17666d830a6e36337ff692e75d5f791e130ac29)
and Kwavers at
[`6e126dc`](https://github.com/ryancinsight/kwavers/tree/6e126dc57a7d6fb41ff42d6b5ea7ca7e1ecb79f4). Fetched defaults
are Electra [`c0308d06`](https://github.com/ryancinsight/electra/tree/c0308d06b6afebe87b935f99b0d4628532768ea2) and Kwavers
[`e2acdad`](https://github.com/ryancinsight/kwavers/tree/e2acdad92c539858b0f7263221437db06e55165c).

## Decision

Keep 0.6.0 additive and compatible with existing Typenum callers. Track removal
as a separate major migration. The migration replaces every production Typenum
edge with the native exponent contract, updates all first-party callers in
dependency order, and releases only after provider and consumer contracts are
checked against one immutable revision set.

The acceptance oracle is executable: `cargo metadata --locked
--format-version 1` and `cargo tree --locked -e normal,build --invert typenum`
must show no production Typenum edge in Aequitas or registered consumers.
Consumer contract tests must build against the selected provider revision.
During development, `cargo semver-checks check-release
--baseline-rev 4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3 --package aequitas`
records the break against the fetched development base. Only after additive
0.6.0 publishes, `cargo semver-checks check-release --baseline-version 0.6.0
--package aequitas` records the release break. Electra's full
`python scripts/check-dependencies.py --strict-transitive` gate remains
separate; removing Typenum removes one inherited edge and cannot alone satisfy
the remaining closure.

## Rejected alternatives

- Retaining a Typenum compatibility layer preserves the dependency closure and
  creates a second public exponent vocabulary.
- Removing only internal imports leaves public bounds and downstream callers
  unchanged, so it does not close Electra's inherited dependency check.
- Reclassifying the additive 0.6.0 release as a breaking migration would
  invalidate its current consumer qualification and release scope.

## Consequences

The migration requires a coordinated provider and consumer release. Electra and
Kwavers remain on the published Typenum contract until the selected provider
revision, lockfiles, SemVer result and consumer tests are all landed. The exact
Typenum import inventory is a prerequisite to source changes.

## Overturning evidence

If a supported consumer requires Typenum as an external public contract, the
scope is revised before implementation and the dependency remains an explicit
boundary rather than being hidden behind an adapter.
