# aequitas Atlas v1 release handoffs

Atlas audited [`5615ccfd`](https://github.com/ryancinsight/aequitas/commit/5615ccfd9f3df95f34df4e4058e295f58ba24aa6) on 2026-12-02. Default [`5615ccfd`](https://github.com/ryancinsight/aequitas/commit/5615ccfd9f3df95f34df4e4058e295f58ba24aa6) matched the audited gitlink. Start with **0.5.x → 0.6.x** and choose exact package candidate numbers through the local release plan.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **F01**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F02**. Replay strict dimension tests with Electra, physical AD with Coeus, thermal output with Kwavers and geometry with RITK/Helios. Stage breaking type changes on the next local minor once the migration can ship.

## Release checklist

- [ ] Select the next local patch or an existing artifact for evidence-only work. Record the source, resolved crate graph and acceptance target for native dimension algebra, affine temperatures and typed serialization.
- [ ] Close the required incoming gates for the selected crate and run the normal product path. Record native target/device, independent oracle and clean consumer evidence where required.
- [ ] Close the named outgoing handoffs. Record the reviewed artifact or Git revision, consumer lock, enabled feature and acceptance output. Repeat when a dependency or support claim changes.
- [ ] Close the next local minor gate with the compatible provider adoption and publish rehearsal where applicable. Record an individual row for each additional patch sprint and use the local release ledger for the package version.
- [ ] At beta freeze the supported crate, file, binding or application contracts. At RC rerun required consumer and platform paths against the exact release artifacts. Promote the stable line when its local and Atlas handoff exits pass.

## Atlas sprint checkpoints

Use these integration sprint numbers when recording cross-repo evidence. Add the actual local package version, exact revision and target in the same record. The member’s release ladder determines which local patch or minor carries each change.

| Atlas sprint | Deliverable or consumer proof |
| --- | --- |
| [v0.1.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v01x--establish-the-scope-exact-baseline-and-owners) | Check Atlas pin vs local release branch and record any source or manifest drift. |
| [v0.2.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Eunomia subnormal integer powers and scalar layout at the Rust floor (F01). |
| [v0.2.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Aequitas native dimension algebra and affine boundary conversions (F02). |
| [v0.7.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v07x--qualify-cross-product-interoperability-and-distribution) | Dry-run the exact publishable package closure or rebuild the declared Git source from an external checkout. |
| [v0.9.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Compare the supported public API and file compatibility against the local release baseline. |
| [v0.9.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Install the declared artifacts independently and retain consumer feature, version and source evidence. |

## Crates at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`aequitas`](https://github.com/ryancinsight/aequitas/blob/5615ccfd9f3df95f34df4e4058e295f58ba24aa6/Cargo.toml) | 0.5.0 | publish permitted by manifest | — |
| [`aequitas-python`](https://github.com/ryancinsight/aequitas/blob/5615ccfd9f3df95f34df4e4058e295f58ba24aa6/crates/aequitas-python/Cargo.toml) | 0.1.0 | registries=crates-io | `aequitas` |
| [`aequitas-runtime`](https://github.com/ryancinsight/aequitas/blob/5615ccfd9f3df95f34df4e4058e295f58ba24aa6/crates/aequitas-runtime/Cargo.toml) | 0.1.0 | publish permitted by manifest | `aequitas` |
