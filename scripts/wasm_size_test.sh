#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=test_lib.sh
source "$here/test_lib.sh"
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' EXIT

head -c 5000 /dev/zero >"$fixture/maze.wasm"

report=$("$here/wasm_size.sh" "$fixture/maze.wasm" 1000)
expect_match "$report" "^\\| \`maze\\.wasm\` \\| 5000 \\| [0-9]+ \\| 1000 \\|\$"

if "$here/wasm_size.sh" "$fixture/maze.wasm" 5 >/dev/null 2>"$fixture/error"; then
  printf 'a file over the limit must fail\n' >&2
  exit 1
fi
expect_match "$(<"$fixture/error")" 'over the limit of 5$'
printf 'ok\n'
