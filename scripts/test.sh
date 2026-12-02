#!/usr/bin/env bash
# Compile and run the unit tests of every solution*.rs (or only those under a given path).
#   ./scripts/test.sh                         # all problems
#   ./scripts/test.sh problems/01-arrays-and-hashing
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
target="${1:-$root/problems}"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

pass=0; fail=0
while IFS= read -r -d '' file; do
  name="$(basename "$(dirname "$file")")"
  variant="$(basename "$file" .rs)"
  [ "$variant" = solution ] || name="$name-$variant"
  if rustc --edition 2021 --test -A dead_code "$file" -o "$out/$name" 2>"$out/$name.log" \
     && "$out/$name" -q >>"$out/$name.log" 2>&1; then
    echo "✅ $name"; pass=$((pass + 1))
  else
    echo "❌ $name"; cat "$out/$name.log"; fail=$((fail + 1))
  fi
done < <(find "$target" -name 'solution*.rs' -print0 | sort -z)

echo; echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
