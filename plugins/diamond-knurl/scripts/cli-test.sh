#!/usr/bin/env bash
# Run a real SolidCraft 0.67+ host test against a generated analytic cylinder.
set -euo pipefail
cd "$(dirname "$0")/.."
cli="${SOLIDCRAFT_CLI:-solidcraft-cli}"
test -f dist/package/plugin.wasm || { echo "Run build.sh first." >&2; exit 1; }
stage="${CARGO_TARGET_DIR:-target}/cli-test/diamond-knurl"
mkdir -p "$stage"
"$cli" run scripts/fixtures/cylinder.json --param-check strict --results \
  --save "$stage/cylinder.sc" --json-out "$stage/fixture-results.json"
mkdir -p dist/package/tests
cp "$stage/cylinder.sc" dist/package/tests/cylinder.sc
mkdir -p dist/package/tests/mesh
cat > dist/package/tests/mesh/diamond-knurl.obj <<'OBJ'
# Closed tetrahedron fixture in millimetres for the isolated insert-entry test
v 0 0 0
v 4 0 0
v 0 4 0
v 0 0 4
f 1 3 2
f 1 2 4
f 2 3 4
f 3 1 4
OBJ
python3 scripts/make_cli_test.py "$stage/fixture-results.json" cylinder.sc dist/package/tests
"$cli" plugin test dist/package --require-cases
