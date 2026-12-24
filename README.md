# rust-dependency-upgrade

[![CI](https://github.com/Innerdialogue/rust-dependency-upgrade/actions/workflows/ci.yml/badge.svg)](https://github.com/Innerdialogue/rust-dependency-upgrade/actions/workflows/ci.yml)

A portable AI agent skill (`SKILL.md`) for **planning, performing, and verifying safe incremental dependency upgrades in Rust crates and Cargo workspaces**. It inventories manifests, `[workspace.dependencies]`, `[patch]`, `[features]`, `resolver`, and `Cargo.lock`, records a baseline, and triages each upgrade by risk (semver, MSRV, feature unification, duplicate versions from `cargo tree -d`, and dependency types exposed in the public API). It then upgrades one breaking dependency family at a time, updates the lockfile deliberately, migrates renamed APIs and feature flags, and re-runs a fresh set of Cargo gates after every step (`cargo check --workspace --all-targets`, `cargo test` with default features, `--no-default-features`, and `--all-features`, rustdoc with `-D warnings`, and `cargo tree -d`). When an upgrade causes cascading breaks, introduces duplicate incompatible types across a crate boundary, raises the MSRV beyond policy, or breaks the public feature or semver contract, it stops and rolls back that step only.

## When to use this skill

Use this skill when an agent is updating dependencies in a Rust crate or workspace, for example:

- **Routine and automated bumps:** `cargo update`, Dependabot or Renovate pull requests, and manual patch or minor upgrades that still need a baseline and gate comparison.
- **Breaking upgrades:** a major-version jump (`1.x -> 2.x`) or a `0.x` minor jump that Cargo treats as breaking, with renamed, removed, or changed APIs, error types, or features.
- **Duplicate versions:** `cargo tree -d` shows duplicates, or rustc reports `two different versions of crate ... are being used`.
- **Feature-specific failures:** an upgrade fails only under some feature combination, target, or toolchain.
- **Library semver assessment:** preparing a changelog or semver review for a library whose public API exposes dependency types.

It is not for behaviour-preserving restructuring of your own code with no dependency change, for adding enforcement rules or lint gates, or for diagnosing a runtime bug unrelated to a dependency change.

## What's inside

| Path | Purpose |
| --- | --- |
| [`SKILL.md`](SKILL.md) | Core agent workflow: inventory and risk triage, characterization/contract tests, stepwise upgrade, verification gates, stop and rollback criteria, and the per-step report |
| [`references/inventory-and-risk-triage.md`](references/inventory-and-risk-triage.md) | Collecting the manifest and lockfile inventory, diffing `Cargo.lock`, Cargo's semver classification, risk factors (MSRV, feature unification, diamond duplicates, public re-exports), and the triage output |
| [`references/stepwise-upgrade-strategy.md`](references/stepwise-upgrade-strategy.md) | Order of work, the per-step loop, feature renames, splits, and removals, bridging adapters, and checkpoints |
| [`references/verification-and-rollback.md`](references/verification-and-rollback.md) | Baseline commands, gates after every step, optional ecosystem gates, stop and rollback criteria, how to roll back, and a reporting template |
| [`fixtures/verify.sh`](fixtures/verify.sh) | Verification runner for the three upgrade fixture groups, including parity checks, expected-fail checks, Clippy, and rustfmt checks |
| [`fixtures/README.md`](fixtures/README.md) | Individual fixture crates and workspaces, the scenario each group models, intentional duplicate package names, and the gate results |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | Read-only CI (`contents: read`) validating `SKILL.md` frontmatter and running `fixtures/verify.sh` |

## Quick install

Clone or copy this repository as `rust-dependency-upgrade` into your coding agent's skills directory (keeping `SKILL.md`, `references/`, and `fixtures/` together):

```sh
# Generic / shared agents directory
git clone https://github.com/Innerdialogue/rust-dependency-upgrade.git .agents/skills/rust-dependency-upgrade

# Claude Code
git clone https://github.com/Innerdialogue/rust-dependency-upgrade.git .claude/skills/rust-dependency-upgrade

# Cursor
git clone https://github.com/Innerdialogue/rust-dependency-upgrade.git .cursor/skills/rust-dependency-upgrade
```

Or point your agent directly at [`SKILL.md`](SKILL.md) before it upgrades dependencies in a Rust crate or workspace.

## Repository layout

```
rust-dependency-upgrade/
├── SKILL.md                                # the skill instructions
├── references/
│   ├── inventory-and-risk-triage.md
│   ├── stepwise-upgrade-strategy.md
│   └── verification-and-rollback.md
├── fixtures/                               # offline dependency-upgrade fixtures
│   ├── README.md
│   ├── verify.sh
│   ├── a-breaking-major/                   # codec-v1/, codec-v2/, before/, after/, naive-broken/
│   ├── b-diamond-version/                  # broken/ and fixed/ workspaces
│   └── c-feature-rename/                   # frame-v1/, frame-v2/, broken/, partial-broken/, fixed/
├── .github/
│   └── workflows/
│       └── ci.yml                          # read-only CI: metadata check + fixtures/verify.sh
├── README.md
├── LICENSE
└── .gitignore
```

## Prerequisites

- `cargo` and `rustdoc` (both ship with a standard Rust toolchain), needed to run the Cargo gates and the fixture crates.
- `git`, useful for reviewing the `Cargo.lock` diff and restoring a previous manifest and lockfile when a step is rolled back.
- A POSIX shell (`sh`) to run the fixture verification script.
- Code that the user has authorised the agent to execute. When execution is not authorised, the skill reports the relevant checks as `Not run`.

Optional tools:

- `cargo-clippy` (`clippy`) and `rustfmt` (`cargo fmt`), for lint and formatting regressions, including new deprecation warnings.
- `cargo-audit`, `cargo-deny`, and `cargo-outdated`, for advisories, licence and duplicate-version policy, and remaining available upgrades.
- `cargo-semver-checks`, for checking public API breaks in your own library after an upgrade.
- `cargo-hack`, for running the full feature-combination matrix.
- `cargo-msrv` (or `cargo +<msrv> check`), for checking that the MSRV still holds.

The fixtures were tested with `rustc 1.85.1` / `cargo 1.85.1` / `rustdoc 1.85.1`. All fixture crates use edition 2021 (the two workspace root manifests are virtual workspaces with no `[package]`) and depend only on local `path` crates, so they build offline.

## Running the fixture tests

From the repository root:

```sh
sh fixtures/verify.sh
```

The script gives every Cargo invocation its own private `mktemp -d` directory as `CARGO_TARGET_DIR`, so an inherited or shared `CARGO_TARGET_DIR` is never used, modified, or cleaned, and it removes that temporary directory afterwards. It builds offline (`CARGO_NET_OFFLINE=true`) and requires zero compiler warnings on checks that are expected to pass.

The fixtures are self-contained, zero-external-dependency crates and workspaces that model dependency upgrades with local `path` crates standing in for registry versions. Because Cargo identifies packages by name and version, modelling "the same dependency at two versions" deliberately reuses a package name (`a_major_kv`, `b_diamond_codec`, `c_feature_frame`) in two directories; [`fixtures/README.md`](fixtures/README.md) lists these.

- **A, `a-breaking-major`:** a settings consumer of `a_major_kv`. Version 2.0 renames `parse_pairs` to `parse_entries`, returns `Entry` structs instead of tuples, and replaces `String` errors with a `#[non_exhaustive]` `KvError` enum. The three consumers (`before`, `naive-broken`, `after`) share a byte-identical `tests/contract.rs` (7 behaviour tests), which the script checks with `cmp`. `before` (on 1.4.2) and `after` (migrated to 2.0.0 with an adapter that maps `Entry` and `KvError` back to the stable contract) must pass `cargo check --all-targets`, `cargo test`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`. `naive-broken` (manifest bumped to 2.0, source not migrated) must fail `cargo check --all-targets` (exit 101) with `cannot find function \`parse_pairs\` in crate \`a_major_kv\``.
- **B, `b-diamond-version`:** a workspace (`issuer`, `verifier`, `gateway`) where `b_diamond_codec::Token` crosses the public boundary from `issuer` to `verifier` inside `gateway`. `broken` is a partial upgrade (verifier on 2.x, issuer still on 1.x): `cargo tree -d` must list `b_diamond_codec v1.0.0` and `b_diamond_codec v2.0.0`, and `cargo check --workspace --all-targets` must fail (exit 101) with `error[E0308]: mismatched types` and `two different versions of crate \`b_diamond_codec\` are being used`. `fixed` unifies both members on 2.x through `[workspace.dependencies]`: `cargo tree -d` must print `nothing to print`, and `cargo check --workspace --all-targets`, `cargo test --workspace`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` must pass. The two `b_diamond_codec` versions are non-member path dependencies listed under `exclude`, because Cargo rejects a workspace with two members of the same package name.
- **C, `c-feature-rename`:** `c_feature_frame` 2.0 renames feature `checksum` (default in 1.x) to `digest` and splits it into `digest-encode` and `digest-verify`, while the consumer's public feature stays `checksum`. The matrix legs are default, `--no-default-features`, `--all-features`, and `--features checksum`. `broken` (stale `checksum = ["c_feature_frame/checksum"]` forwarding) must fail every leg at resolution (exit 101) with `c_feature_frame` does not have these features. `partial-broken` (only half of the split forwarded) compiles and must pass `--no-default-features` (the trap: one green leg hides the bug), while the other three legs must fail (exit 101) with `assertion failed: wire_verify(&frame)`. `fixed` (both halves forwarded) must pass all four legs and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`.

The script treats each expected failure as an **expected fail** and only succeeds when the command exits with exactly 101 and the output contains every expected diagnostic string, so a failure for a different reason is still reported as a problem.

When `cargo clippy` is installed, the script runs `cargo clippy --all-targets -- -D warnings` on the four upgraded crates (`a-breaking-major/before`, `a-breaking-major/after`, `b-diamond-version/fixed`, and `c-feature-rename/fixed`). The deliberately broken crates are not held to the lint gate. When `cargo fmt` is installed, it runs `cargo fmt --all --check` on those same four. If either tool is missing, the script prints `SKIP` for those checks. It also reports `cargo-audit`, `cargo-deny`, `cargo-outdated`, `cargo-semver-checks`, `cargo-hack`, and `cargo-msrv` as `SKIP` / `Not run`.

Running `cargo` in the fixtures generates `Cargo.lock` files. `verify.sh` records any lockfiles that already existed, removes only newly created ones when it exits or is interrupted, and restores any pre-existing `Cargo.lock` byte-for-byte if Cargo rewrote it. `**/Cargo.lock` is also listed in `.gitignore`.

Individual fixtures are described in [`fixtures/README.md`](fixtures/README.md).

## Continuous integration

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on pushes and pull requests to `main` with read-only repository permissions (`contents: read`). It checks that `SKILL.md` has valid frontmatter with non-empty `name` and `description` fields, prints the Rust toolchain, rustdoc, Clippy, and rustfmt versions, runs `sh fixtures/verify.sh`, and confirms that no `Cargo.lock` or `target/` directory is left behind. Because `verify.sh` runs the Clippy and `cargo fmt` checks itself whenever those tools are installed, they are covered by that same run on runners that have Clippy and rustfmt.

## Tested Hosts

Cross-host assistant testing: **Not yet tested**.

| Host | Status |
| --- | --- |
| Claude Code | Not yet tested |
| Cursor | Not yet tested |
| Codex | Not yet tested |
| Other `SKILL.md`-compatible agents | Not yet tested |

The fixtures were verified locally with `rustc 1.85.1` / `cargo 1.85.1` / `rustdoc 1.85.1`. `cargo clippy`, `cargo fmt`, `cargo-audit`, `cargo-deny`, `cargo-outdated`, `cargo-semver-checks`, `cargo-hack`, and `cargo-msrv` were not installed locally, so the Clippy, rustfmt, and optional ecosystem checks were skipped there. No assistant-level evaluation or A/B benchmark of the skill has been run.

## Attribution

Inspired by [`plugins/framework-migration/skills/dependency-upgrade/SKILL.md`](https://github.com/wshobson/agents/blob/main/plugins/framework-migration/skills/dependency-upgrade/SKILL.md) in [wshobson/agents](https://github.com/wshobson/agents) (MIT licence, `Copyright (c) 2024 Seth Hobson`). The Rust/Cargo workflow, guidance, reference documents, and fixtures here are original and adapted for Cargo manifests, lockfiles, feature unification, duplicate versions, and semver.

## Licence

[MIT](LICENSE). Copyright (c) 2026 innerdialogue.
