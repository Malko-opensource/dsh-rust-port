#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Apply (or with "restore", undo) one batch of independent mutations, each
# aimed at one test. Originals are kept under mutate/orig/.
set -e
S=$DSH_FACTORY/dsh-rust-port-checks/core-mcp/runtime/src/plugins
O=$DSH_FACTORY/dsh-rust-port-checks/core-mcp/mutate/orig
FILES="mcp/manager.rs mcp/resources.rs mcp/account.rs credentials/local.rs mcp/wire/client.rs"
if [ "$1" = restore ]; then
  for f in $FILES; do cp "$O/$(echo $f | tr / _)" "$S/$f"; done; exit 0
fi
mkdir -p $O; for f in $FILES; do cp "$S/$f" "$O/$(echo $f | tr / _)"; done
# M1 manager: a stdio entry without a command is accepted (server_rows_register_for_their_lifetime).
perl -0pi -e 's/if empty\("command"\) \{/if false \&\& empty("command") {/' $S/mcp/manager.rs
# M2 resources: blobs are rendered verbatim (resource_tools_follow_the_connected_server).
perl -0pi -e 's/"\[binary resource: \{\} base64 characters; available to programmatic callers\]"/"{}"/' $S/mcp/resources.rs
# M3 account: a closed server offers no retry (displays_match_the_recorded_present).
perl -0pi -e 's/ManagedStatus::Client\(Status::Closed \{ \.\. \}\) => unavailable\(true/ManagedStatus::Client(Status::Closed { .. }) => unavailable(false/' $S/mcp/account.rs
# M4 credentials: the partial mask needs one more hidden character (values_round_trip_and_mask_by_code_points).
perl -0pi -e 's/if hidden < 8 \{/if hidden < 9 {/' $S/credentials/local.rs
# M5 wire: the cancellation reason drops the error name (modern_session_writes_the_recorded_lines).
perl -0pi -e 's/json!\(\{"requestId": id, "reason": reason.display\(\)\}\)/json!({"requestId": id, "reason": reason.message.clone()})/' $S/mcp/wire/client.rs
for f in $FILES; do cmp -s "$S/$f" "$O/$(echo $f | tr / _)" && echo "UNCHANGED $f"; done; echo applied
