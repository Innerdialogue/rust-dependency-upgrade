# Fixtures for `rust-dependency-upgrade`

Self-contained Cargo crates and workspaces with **zero external dependencies**. They build offline on `rustc 1.85.1` / `cargo 1.85.1`, use `edition = "2021"` and `publish = false`, and depend only on local `path = "..."` crates. Run everything with:

```sh
sh fixtures/verify.sh
```

## Duplicate package names (intentional)

Cargo identifies packages by name and version, so modelling "the same dependency at two versions" requires the same `[package] name` in two directories. These are the only repeated package names:

| Package name | Where | Why |
|--------------|-------|-----|
| `a_major_kv` | `a-breaking-major/codec-v1` (1.4.2), `a-breaking-major/codec-v2` (2.0.0) | Same dependency before/after a major upgrade; the consumers are separate crates, never one workspace |
| `b_diamond_codec` | `b-diamond-version/{broken,fixed}/codec-v1` (1.0.0), `.../codec-v2` (2.0.0) | Real duplicate-version diamond inside one workspace graph |
| `c_feature_frame` | `c-feature-rename/frame-v1` (1.3.0), `frame-v2` (2.0.0) | Same dependency before/after a feature rename+split; `frame-v1` is reference only and is not built |

All other package names are unique. The three pair-A consumers also set `[lib] name = "a_major_settings"` (a library target name, not a package name) so their contract test files are byte-identical.

**Workspace caveat:** Cargo rejects a workspace that lists two *members* with the same package name (`two packages named ... in this workspace`). Pair B therefore keeps `codec-v1` and `codec-v2` as non-member path dependencies via `exclude`. They are still resolved into the workspace graph, producing a real `cargo tree -d` duplicate and the real rustc diagnostic.

## Pair A — Breaking major-version upgrade (`a-breaking-major/`)

`a_major_kv` 2.0 renames `parse_pairs` to `parse_entries`, returns `Entry` structs instead of tuples, and replaces `String` errors with a `#[non_exhaustive]` `KvError` enum.

| Directory | Package | State |
|-----------|---------|-------|
| `codec-v1/` | `a_major_kv` 1.4.2 | Old dependency |
| `codec-v2/` | `a_major_kv` 2.0.0 | New dependency |
| `before/` | `a_major_settings_before` | Consumer on 1.x |
| `naive-broken/` | `a_major_settings_naive` | Manifest bumped to 2.0, source not migrated |
| `after/` | `a_major_settings_after` | Migrated: adapter maps `Entry` and `KvError` back to the stable contract |

`tests/contract.rs` is byte-identical in all three consumers (7 behaviour tests: ordering, comments, duplicate keys, empty values, stable error messages and line numbers).

Gates: `before` and `after` pass `cargo check --all-targets`, `cargo test`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`. `naive-broken` fails `cargo check --all-targets` with exit 101 and `cannot find function `parse_pairs` in crate `a_major_kv``.

## Pair B — Diamond / duplicate-version hazard (`b-diamond-version/`)

Workspace members: `issuer`, `verifier`, `gateway`. The `b_diamond_codec::Token` type crosses the public boundary from `issuer` to `verifier` inside `gateway`.

| Directory | Packages | State |
|-----------|----------|-------|
| `broken/` | `b_diamond_broken_issuer`, `b_diamond_broken_verifier`, `b_diamond_broken_gateway`, `b_diamond_codec` 1.0.0 / 2.0.0 | Partial upgrade: verifier on 2.x, issuer still on 1.x |
| `fixed/` | `b_diamond_fixed_issuer`, `b_diamond_fixed_verifier`, `b_diamond_fixed_gateway`, `b_diamond_codec` 1.0.0 / 2.0.0 | Both members use `b_diamond_codec = { workspace = true }` pointing at 2.x; issuer migrated to the 2.x struct |

Gates: `broken` — `cargo tree -d` lists `b_diamond_codec v1.0.0` and `b_diamond_codec v2.0.0`; `cargo check --workspace --all-targets` fails with exit 101, `error[E0308]: mismatched types`, `expected `b_diamond_codec::Token`, found a different `b_diamond_codec::Token``, and `two different versions of crate `b_diamond_codec` are being used`. `fixed` — `cargo tree -d` prints `nothing to print`, and `cargo check --workspace --all-targets`, `cargo test --workspace`, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass.

## Pair C — Feature rename and split (`c-feature-rename/`)

`c_feature_frame` 1.x has feature `checksum` (default). 2.0 renamed it to `digest` and split it into `digest-encode` and `digest-verify`. The consumer's public feature stays `checksum`.

| Directory | Package | Forwarding |
|-----------|---------|------------|
| `broken/` | `c_feature_wire_broken` | `checksum = ["c_feature_frame/checksum"]` (stale) |
| `partial-broken/` | `c_feature_wire_partial` | `checksum = ["c_feature_frame/digest-encode"]` (only half the split) |
| `fixed/` | `c_feature_wire_fixed` | `checksum = ["c_feature_frame/digest"]` (both halves) |

`tests/feature_matrix.rs` is identical across the three apart from the crate name it imports. Matrix legs: default, `--no-default-features`, `--all-features`, `--features checksum`.

Gates: `broken` fails every leg at resolution with exit 101 and `depends on `c_feature_frame`, with features: `checksum` but `c_feature_frame` does not have these features`. `partial-broken` compiles, passes `--no-default-features` (the trap: one green leg hides the bug) and fails the other three legs with `assertion failed: wire_verify(&frame)`. `fixed` passes all four legs and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`.

## `verify.sh`

- POSIX `sh`, `set -eu`, `CARGO_NET_OFFLINE=true`.
- Every cargo invocation uses a private `mktemp -d` directory as `CARGO_TARGET_DIR`, so neither a caller's shared `CARGO_TARGET_DIR` nor the repo receives build output.
- Records and snapshots every pre-existing `Cargo.lock` under `fixtures/`. A `trap` on `EXIT INT TERM` restores any pre-existing lockfile Cargo rewrote (byte-for-byte), deletes only newly generated lockfiles, removes any `target/` inside the fixtures, and deletes the temporary directory.
- Expected passes must exit 0 with no `warning` lines. Expected failures must exit exactly 101 **and** contain every listed diagnostic or assertion string.
- Checks fixture parity (shared contract tests unchanged).
- Runs `cargo clippy` and `cargo fmt --check` only when installed; otherwise prints `SKIP`. Prints `SKIP` / `Not run` for the optional ecosystem tools.
