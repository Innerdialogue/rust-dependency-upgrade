#!/bin/sh
# Verifies the rust-dependency-upgrade fixtures. POSIX sh + cargo only; offline.
# Exit 0 if every expected-pass and expected-fail check matches expectations, 1 otherwise.
# - Uses a private mktemp -d root as CARGO_TARGET_DIR for every cargo invocation,
#   so neither a caller's shared CARGO_TARGET_DIR nor the repo receives build output.
# - Records and snapshots pre-existing Cargo.lock files anywhere under fixtures/;
#   on exit/interrupt/termination removes ONLY newly generated Cargo.lock files
#   and restores any pre-existing one that Cargo rewrote, byte-for-byte.
# - An expected failure counts only if the command exits with the exact expected
#   status (101) AND its output contains every expected diagnostic / assertion string.
set -eu
cd "$(dirname "$0")" || exit 1
fails=0

tmp_root=$(mktemp -d "${TMPDIR:-/tmp}/rdu-verify.XXXXXX") || exit 1
preexisting_locks="$tmp_root/preexisting_locks"
: > "$preexisting_locks"
mkdir -p "$tmp_root/locks"

snapshot_name() {
  printf '%s' "$1" | tr '/: ' '___'
}

find . -name Cargo.lock -type f | sed 's#^\./##' | sort > "$tmp_root/found_locks"
while IFS= read -r lock; do
  [ -n "$lock" ] || continue
  printf '%s\n' "$lock" >> "$preexisting_locks"
  cp "$lock" "$tmp_root/locks/$(snapshot_name "$lock").lock"
done < "$tmp_root/found_locks"

cleanup() {
  while IFS= read -r lock; do
    [ -n "$lock" ] || continue
    saved="$tmp_root/locks/$(snapshot_name "$lock").lock"
    if [ -f "$saved" ] && ! cmp -s "$saved" "$lock"; then
      cp "$saved" "$lock"
    fi
  done < "$preexisting_locks"
  find . -name Cargo.lock -type f | sed 's#^\./##' > "$tmp_root/now_locks" 2>/dev/null || true
  while IFS= read -r lock; do
    [ -n "$lock" ] || continue
    if ! grep -qxF "$lock" "$preexisting_locks" 2>/dev/null; then
      rm -f "$lock"
    fi
  done < "$tmp_root/now_locks"
  find . -name target -type d -prune -exec rm -rf {} + 2>/dev/null || true
  rm -rf "$tmp_root"
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

export CARGO_NET_OFFLINE=true

has_clippy=0
if cargo clippy --version >/dev/null 2>&1; then
  has_clippy=1
fi
has_fmt=0
if cargo fmt --version >/dev/null 2>&1; then
  has_fmt=1
fi

target_for() {
  printf '%s/%s' "$tmp_root" "$(printf '%s' "$1" | tr '/: ' '___')"
}

# run_gate DIR LABEL EXPECT(pass|fail) [EXPECTED_TEXT...] -- COMMAND...
run_gate() {
  dir=$1
  label=$2
  expect=$3
  shift 3
  texts=""
  while [ "$#" -gt 0 ] && [ "$1" != "--" ]; do
    texts="$texts
$1"
    shift
  done
  shift
  crate_target=$(target_for "$dir")
  set +e
  out=$(cd "$dir" && CARGO_TARGET_DIR="$crate_target" "$@" 2>&1)
  code=$?
  set -e

  ok=1
  if [ "$expect" = "pass" ]; then
    [ "$code" -eq 0 ] || ok=0
  else
    [ "$code" -eq 101 ] || ok=0
  fi
  missing=""
  old_ifs=$IFS
  IFS='
'
  for t in $texts; do
    if ! printf '%s\n' "$out" | grep -qF -- "$t"; then
      ok=0
      missing="$missing [$t]"
    fi
  done
  IFS=$old_ifs

  if [ "$ok" -eq 1 ]; then
    if [ "$expect" = "pass" ]; then
      echo "OK    $label (expected pass, exit $code)"
    else
      echo "OK    $label (expected fail, exit $code, diagnostic matched)"
    fi
  else
    echo "BAD   $label (unexpected result: exit $code, expected $expect)${missing:+; missing text:$missing}"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi

  if [ "$expect" = "pass" ] && printf '%s\n' "$out" | grep -q '^warning'; then
    echo "WARN  $label produced warnings"
    fails=$((fails + 1))
  fi
}

# expect_duplicates DIR LABEL yes|no
# cargo tree -d exits 0 either way; the verdict is whether it lists the duplicate.
expect_duplicates() {
  dir=$1
  label=$2
  want=$3
  set +e
  out=$(cd "$dir" && CARGO_TARGET_DIR="$(target_for "$dir")" cargo tree -d 2>&1)
  code=$?
  set -e
  has_v1=0
  has_v2=0
  nothing=0
  printf '%s\n' "$out" | grep -qF 'b_diamond_codec v1.0.0' && has_v1=1
  printf '%s\n' "$out" | grep -qF 'b_diamond_codec v2.0.0' && has_v2=1
  printf '%s\n' "$out" | grep -qF 'nothing to print' && nothing=1
  ok=0
  if [ "$code" -eq 0 ]; then
    if [ "$want" = "yes" ] && [ "$has_v1" -eq 1 ] && [ "$has_v2" -eq 1 ]; then ok=1; fi
    if [ "$want" = "no" ] && [ "$has_v1" -eq 0 ] && [ "$has_v2" -eq 0 ] && [ "$nothing" -eq 1 ]; then ok=1; fi
  fi
  if [ "$ok" -eq 1 ]; then
    if [ "$want" = "yes" ]; then
      echo "OK    $label (duplicate b_diamond_codec v1.0.0 + v2.0.0 listed, exit $code)"
    else
      echo "OK    $label (zero duplicates: 'nothing to print', exit $code)"
    fi
  else
    echo "BAD   $label (unexpected cargo tree -d result, exit $code, wanted duplicates=$want)"
    printf '%s\n' "$out" | sed 's/^/      /'
    fails=$((fails + 1))
  fi
}

check_parity() {
  if [ -f "$1" ] && [ -f "$2" ] && cmp -s "$1" "$2"; then
    echo "OK    $3 (identical files)"
  else
    echo "BAD   $3 (files differ or missing: $1 vs $2)"
    fails=$((fails + 1))
  fi
}

check_parity_rename() {
  if [ -f "$1" ] && [ -f "$2" ] && [ "$(sed "s/$3/CRATE/g" "$1")" = "$(sed "s/$4/CRATE/g" "$2")" ]; then
    echo "OK    $5 (identical apart from crate name)"
  else
    echo "BAD   $5 (differs beyond crate name: $1 vs $2)"
    fails=$((fails + 1))
  fi
}

echo "== Toolchain"
rustc --version
cargo --version

echo "== Fixture parity"
check_parity a-breaking-major/before/tests/contract.rs a-breaking-major/after/tests/contract.rs \
  "A contract tests before/after"
check_parity a-breaking-major/before/tests/contract.rs a-breaking-major/naive-broken/tests/contract.rs \
  "A contract tests before/naive-broken"
check_parity a-breaking-major/before/src/lib.rs a-breaking-major/naive-broken/src/lib.rs \
  "A naive-broken source is the unmigrated before source"
check_parity_rename c-feature-rename/broken/tests/feature_matrix.rs c-feature-rename/fixed/tests/feature_matrix.rs \
  c_feature_wire_broken c_feature_wire_fixed "C feature-matrix tests broken/fixed"
check_parity_rename c-feature-rename/partial-broken/tests/feature_matrix.rs c-feature-rename/fixed/tests/feature_matrix.rs \
  c_feature_wire_partial c_feature_wire_fixed "C feature-matrix tests partial-broken/fixed"

echo "== A: breaking major-version upgrade (before / naive-broken / after)"
for d in before after; do
  run_gate "a-breaking-major/$d" "A $d: cargo check --all-targets" pass -- cargo check --all-targets
  run_gate "a-breaking-major/$d" "A $d: cargo test (shared contract)" pass "test result: ok. 7 passed" -- cargo test
  run_gate "a-breaking-major/$d" "A $d: RUSTDOCFLAGS=-D warnings cargo doc --no-deps" pass -- \
    env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
done
run_gate a-breaking-major/naive-broken "A naive-broken: cargo check --all-targets (v2 bump without migration)" fail \
  'error[E0425]' 'cannot find function `parse_pairs` in crate `a_major_kv`' \
  -- cargo check --all-targets

echo "== B: diamond-dependency / duplicate-version hazard (broken / fixed workspace)"
expect_duplicates b-diamond-version/broken "B broken: cargo tree -d" yes
run_gate b-diamond-version/broken "B broken: cargo check --workspace --all-targets" fail \
  'error[E0308]: mismatched types' \
  'expected `b_diamond_codec::Token`, found a different `b_diamond_codec::Token`' \
  'different versions of crate `b_diamond_codec`' \
  -- cargo check --workspace --all-targets
expect_duplicates b-diamond-version/fixed "B fixed: cargo tree -d" no
run_gate b-diamond-version/fixed "B fixed: cargo check --workspace --all-targets" pass -- \
  cargo check --workspace --all-targets
run_gate b-diamond-version/fixed "B fixed: cargo test --workspace" pass "issued_token_is_accepted ... ok" -- \
  cargo test --workspace
run_gate b-diamond-version/fixed "B fixed: RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps" pass -- \
  env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

echo "== C: feature-flag rename and split (broken / partial-broken / fixed)"
for leg in default no-default all checksum; do
  case $leg in
    default) args="" ;;
    no-default) args="--no-default-features" ;;
    all) args="--all-features" ;;
    checksum) args="--features checksum" ;;
  esac
  # shellcheck disable=SC2086
  run_gate c-feature-rename/broken "C broken: cargo test $args (leg $leg)" fail \
    'failed to select a version for `c_feature_frame`' \
    'depends on `c_feature_frame`' \
    '`checksum`' \
    'does not have' \
    -- cargo test $args
done
run_gate c-feature-rename/partial-broken "C partial-broken: cargo test (leg default)" fail \
  'assertion failed: wire_verify(&frame)' -- cargo test
run_gate c-feature-rename/partial-broken "C partial-broken: cargo test --no-default-features (leg no-default passes: the trap)" pass \
  'test result: ok. 1 passed' -- cargo test --no-default-features
run_gate c-feature-rename/partial-broken "C partial-broken: cargo test --all-features (leg all)" fail \
  'assertion failed: wire_verify(&frame)' -- cargo test --all-features
run_gate c-feature-rename/partial-broken "C partial-broken: cargo test --features checksum (leg checksum)" fail \
  'assertion failed: wire_verify(&frame)' -- cargo test --features checksum
for leg in default no-default all checksum; do
  case $leg in
    default) args="" ;;
    no-default) args="--no-default-features" ;;
    all) args="--all-features" ;;
    checksum) args="--features checksum" ;;
  esac
  # shellcheck disable=SC2086
  run_gate c-feature-rename/fixed "C fixed: cargo test $args (leg $leg)" pass \
    'test result: ok. 1 passed' -- cargo test $args
done
run_gate c-feature-rename/fixed "C fixed: RUSTDOCFLAGS=-D warnings cargo doc --no-deps --all-features" pass -- \
  env RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

echo "== Optional tools"
OPTIONAL_DIRS="
a-breaking-major/before
a-breaking-major/after
b-diamond-version/fixed
c-feature-rename/fixed
"
for dir in $OPTIONAL_DIRS; do
  if [ "$has_clippy" -eq 1 ]; then
    run_gate "$dir" "$dir clippy --all-targets -- -D warnings" pass -- \
      cargo clippy --all-targets -- -D warnings
  else
    echo "SKIP  $dir clippy (cargo clippy not installed)"
  fi
  if [ "$has_fmt" -eq 1 ]; then
    set +e
    out=$(cd "$dir" && cargo fmt --all --check 2>&1)
    code=$?
    set -e
    if [ "$code" -eq 0 ]; then
      echo "OK    $dir fmt --check (expected pass, exit 0)"
    else
      echo "BAD   $dir fmt --check (unexpected exit $code)"
      printf '%s\n' "$out" | sed 's/^/      /'
      fails=$((fails + 1))
    fi
  else
    echo "SKIP  $dir fmt (cargo fmt not installed)"
  fi
done
for tool in cargo-audit cargo-deny cargo-outdated cargo-semver-checks cargo-hack cargo-msrv; do
  echo "SKIP  optional ecosystem gate $tool (Not run by fixture verification)"
done

echo
if [ "$fails" -eq 0 ]; then
  echo "All fixture checks matched expectations."
  exit 0
fi
echo "$fails fixture check(s) did not match expectations."
exit 1
