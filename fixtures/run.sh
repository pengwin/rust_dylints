#!/usr/bin/env bash
# Lint the fixture crates with each library and compare what they emit with
# fixtures/expected/<library>.txt, one `<lint> <number of places>` per line: `bad` must trigger
# exactly those, `good`, `composed` and `macros` nothing.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"

emitted() {
    local library="$1" fixture="$2"
    { cargo dylint --path "$root/lints/$library" --manifest-path "$here/$fixture/Cargo.toml" -- --all-targets --message-format=json 2>/dev/null || true; } |
        python3 -c '
import json, sys
prefixes = ("layout_", "bevy_", "testing_")
places = set()
for line in sys.stdin:
    try:
        message = json.loads(line).get("message") or {}
    except ValueError:
        continue
    code = str((message.get("code") or {}).get("code", ""))
    if code.startswith(prefixes):
        # One place per lint, file and line: a target compiled twice (lib and its tests) counts once.
        for span in message.get("spans") or [{}]:
            if span.get("is_primary", True):
                places.add((code, span.get("file_name"), span.get("line_start")))
counts = {}
for code, _, _ in places:
    counts[code] = counts.get(code, 0) + 1
print("\n".join(f"{code} {count}" for code, count in sorted(counts.items())))'
}

status=0
for expected_file in "$here"/expected/*.txt; do
    library="$(basename "$expected_file" .txt)"
    bad="$(emitted "$library" bad)"
    if [[ "$bad" != "$(cat "$expected_file")" ]]; then
        echo "$library: bad fixture lint set differs" >&2
        diff "$expected_file" <(echo "$bad") >&2 || true
        status=1
    fi
    for fixture in good composed macros; do
        silent="$(emitted "$library" "$fixture")"
        if [[ -n "$silent" ]]; then
            echo "$library: $fixture fixture triggered lints:" >&2
            echo "$silent" >&2
            status=1
        fi
    done
done
[[ $status -eq 0 ]] && echo "fixtures ok"
exit $status
