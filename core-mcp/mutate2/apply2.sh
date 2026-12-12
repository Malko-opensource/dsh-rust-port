#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
set -e
S=$DSH_FACTORY/dsh-rust-port-checks/core-mcp/runtime/src/plugins
O=$DSH_FACTORY/dsh-rust-port-checks/core-mcp/mutate2/orig2
FILES="mcp/wire/stdio.rs mcp/wire/http.rs"
if [ "$1" = restore ]; then
  for f in $FILES; do cp "$O/$(echo $f | tr / _)" "$S/$f"; cmp "$O/$(echo $f | tr / _)" "$S/$f"; done; echo restored; exit 0
fi
mkdir -p $O; for f in $FILES; do cp "$S/$f" "$O/$(echo $f | tr / _)"; done
# C alone: a framing overflow keeps the session (text_ids_match_only_their_number_and_overflow_closes).
perl -0pi -e 's/super::runtime::spawn\(transport\.close\(\)\);/let _ = transport;/' $S/mcp/wire/stdio.rs
# H': the SSE id survives a dispatch (sse_events_dispatch_as_eventsource_parser_does).
perl -0pi -e 's/id: self\.id\.take\(\),/id: self.id.clone(),/; s/                self\.id = None;\n//' $S/mcp/wire/http.rs
for f in $FILES; do cmp -s "$S/$f" "$O/$(echo $f | tr / _)" && echo "UNCHANGED $f"; done; echo applied
