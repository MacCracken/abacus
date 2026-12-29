#!/usr/bin/env bash
# abacus — every gate: format, lint, the suites, the oracle, and the same bits on three targets.
#
#   bash scripts/gates.sh [count]        # count: the oracle's texts, 120000 without it
#
# Builds run one after another, because they share lib/ and build/. What only runs or reads goes at once. Everything is
# written under build/gates. A target whose host program is missing is SKIPped by name.
set -u
cd "$(dirname "$0")/.." || exit 2
OUT=build/gates
COUNT=${1:-120000}
rm -rf "$OUT" build/tmp-*
mkdir -p "$OUT"
export WINEDEBUG=-all
ulimit -c 0
FAILED=0
fail() { echo "FAILED: $1"; FAILED=1; }

SUITES="number engine units nl plot files app window look shell"
# These once more as where there is no font: with the bitmap one
BITMAP="window look"
cyrius deps --verify > "$OUT/deps.log" 2>&1 || fail "deps --verify"
cyrius fmt --check src/*.cyr src/window/*.cyr programs/*.cyr tests/*.cyr tests/*.tcyr tests/*.bcyr > "$OUT/fmt.log" 2>&1 || fail "fmt: $(tail -3 "$OUT/fmt.log")"
cyrius lint src/*.cyr src/window/*.cyr programs/*.cyr > "$OUT/lint.log" 2>&1
grep -q "warn line" "$OUT/lint.log" && fail "lint: $(grep -c 'warn line' "$OUT/lint.log") warnings"

build() { # build <source> <output> [flags]
    rm -f "$2"
    # shellcheck disable=SC2086
    cyrius build ${3:-} "$1" "$2" > "$OUT/build.log" 2>&1 || fail "build $2"
    grep -E "^(warning|error)" "$OUT/build.log" && fail "warnings in $2"
}
rm -rf build/release
bash scripts/release-build.sh build/release > "$OUT/release.log" 2>&1 || fail "release-build.sh: $(tail -3 "$OUT/release.log")"
grep -E "^(compile .* )?(warning|error)" "$OUT/release.log" && fail "warnings in the release"
# Without the window's libraries, on all three alike: setu does not compile for Windows, and no answer needs them.
build programs/answers.cyr build/answers --no-default-features
build programs/answers.cyr build/answers-aarch64 "--aarch64 --no-default-features"
build programs/answers.cyr build/answers-win.exe "--win --no-default-features"
build programs/shot.cyr build/shot
for s in $SUITES; do build "tests/$s.tcyr" "build/t-$s"; done

for s in $SUITES; do
    ( "build/t-$s" > "$OUT/$s.log" 2>&1; echo $? > "$OUT/$s.rc" ) &
done
for s in $BITMAP; do
    ( "build/t-$s" bitmap > "$OUT/$s-bitmap.log" 2>&1; echo $? > "$OUT/$s-bitmap.rc" ) &
done
python3 -I -B scripts/oracle/truth.py --count "$COUNT" > "$OUT/oracle.log" 2>&1 &
ORACLE=$!
python3 -I -B scripts/oracle/truth.py --write 6000 > "$OUT/lines.txt"
build/answers < "$OUT/lines.txt" > "$OUT/x86_64.out" &
if command -v qemu-aarch64 > /dev/null; then qemu-aarch64 build/answers-aarch64 < "$OUT/lines.txt" > "$OUT/aarch64.out" & else echo "SKIP: aarch64 (no qemu-aarch64)"; fi
if command -v wine > /dev/null; then wine build/answers-win.exe < "$OUT/lines.txt" > "$OUT/win.out" 2> /dev/null & else echo "SKIP: windows (no wine)"; fi
wait $ORACLE || fail "oracle"
wait

for s in $SUITES window-bitmap look-bitmap; do
    echo "$s: $(grep -E 'passed' "$OUT/$s.log")"
    [ "$(cat "$OUT/$s.rc")" = 0 ] || { fail "$s"; grep FAIL "$OUT/$s.log" | head -5; }
done
echo "oracle: $(tail -1 "$OUT/oracle.log")"
for t in aarch64 win; do
    [ -e "$OUT/$t.out" ] || continue
    if cmp -s "$OUT/x86_64.out" "$OUT/$t.out" && [ -s "$OUT/$t.out" ]; then echo "$t: the bits of x86_64, $(wc -l < "$OUT/$t.out") lines"; else fail "$t has other bits than x86_64"; fi
done
rm -rf build/tmp-*
[ $FAILED = 0 ] && echo "all gates passed"
exit $FAILED
