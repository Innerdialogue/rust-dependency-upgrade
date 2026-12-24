# rust-dependency-upgrade: agent instructions

## Purpose

This repository packages the `rust-dependency-upgrade` agent skill: it plans, performs, and verifies safe incremental dependency upgrades in Rust crates and Cargo workspaces, triaging upgrade risk, upgrading one breaking dependency family at a time with fresh Cargo gates between steps, and stopping or rolling back on cascading breaks.

## Repository layout

```
rust-dependency-upgrade/
├── SKILL.md                  # the skill instructions (YAML frontmatter + workflow)
├── README.md                 # usage, install, prerequisites, fixture commands, attribution
├── AGENTS.md                 # this file
├── llms.txt                  # machine-readable index of the skill and reference files
├── references/               # supporting guides loaded by SKILL.md
│   ├── inventory-and-risk-triage.md
│   ├── stepwise-upgrade-strategy.md
│   └── verification-and-rollback.md
├── fixtures/                 # offline dependency-upgrade fixtures
│   ├── README.md             # what each fixture models
│   ├── verify.sh             # verification runner
│   ├── a-breaking-major/           # codec-v1/, codec-v2/, before/, after/, naive-broken/
│   ├── b-diamond-version/          # broken/ and fixed/ workspaces
│   └── c-feature-rename/           # frame-v1/, frame-v2/, broken/, partial-broken/, fixed/
├── .github/workflows/ci.yml  # read-only CI: SKILL.md frontmatter check + fixtures/verify.sh
├── LICENSE                   # MIT licence
└── .gitignore
```

## Verifying changes

```sh
sh fixtures/verify.sh
```

The script gives every Cargo invocation its own isolated temporary `CARGO_TARGET_DIR` inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, and removes that temporary directory afterwards. Cargo may generate `Cargo.lock` files; the script removes only the lockfiles newly created by the run and leaves pre-existing ones alone. Do not commit `target/` or `Cargo.lock`. Some fixtures are designed to fail, and the script passes only when those expected failures happen exactly as designed (see [`fixtures/README.md`](fixtures/README.md)).

## Rules for agents editing this repository

- Keep the `SKILL.md` YAML frontmatter valid: `name` must stay `rust-dependency-upgrade` (matching the folder and repository), and `description` must stay non-empty and trigger-focused (when an agent should use the skill).
- Preserve expected-fail versus expected-pass fixture semantics:
  - `a-breaking-major/before` and `after`, `b-diamond-version/fixed`, and `c-feature-rename/fixed` are expected to pass their Cargo gates.
  - `naive-broken`, `b-diamond-version/broken`, `c-feature-rename/broken`, and `partial-broken` are expected fails; each must fail with exit 101 and every expected diagnostic string.
- Do not weaken `fixtures/verify.sh` checks to make a run pass; fix the cause instead.
- Keep CI read-only: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) must keep `permissions: contents: read`, with no deploy steps or secrets.
- Preserve the licence and attribution notices in `LICENSE` and the README Attribution section.
- Use `Innerdialogue` / `innerdialogue` only for the owner or author; never add personal names, emails, or private URLs.
