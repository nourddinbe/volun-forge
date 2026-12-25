#!/usr/bin/env bash
set -euo pipefail

file=${1:?usage: wasm_size.sh <file> <most bytes with gzip>}
limit=${2:?the limit is missing}

size=$(wc -c <"$file")
zipped=$(gzip -9c "$file" | wc -c)

printf '## Size of the WebAssembly\n\n'
printf '| File | Bytes | With gzip | Limit with gzip |\n| --- | --- | --- | --- |\n'
printf "| \`%s\` | %d | %d | %d |\n" "${file##*/}" "$size" "$zipped" "$limit"

if ((zipped > limit)); then
  printf '%s has %d bytes with gzip, over the limit of %d\n' "$file" "$zipped" "$limit" >&2
  exit 1
fi
