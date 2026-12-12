#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation batch for the session host: one compile + test run per mutant, sequential.
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
F='plugins::session_host'
sh $M history.rs 's/(Address::Session \{ \.\. \} => \{\n\s+if) header/$1 false \&\& header/' $F
sh $M commands.rs 's/if title\.0\.is_empty\(\)/if false/' $F
sh $M search.rs 's/header\.cwd\.is_some\(\) \&\& header\.origin\.is_none\(\)/header.cwd.is_some()/' $F
sh $M session_query/documents.rs 's/query\.replace\([^)]*\)/query.to_string()/' $F
sh $M session_query/mod.rs 's/if payload\.generation != generation/if false/' $F
sh $M follow.rs 's/count\.map_or\(available, \|count\| count\.min\(available\)\)/count.map_or(available, |_| available)/' $F
sh $M ../overrides/runtime/src/projection_fold.rs 's/if next\.same\(&state\) \{/if false {/' $F
sh $M ../overrides/runtime/src/projection_native.rs 's/after\.failure\.is_none\(\) && event\["type"\] == "agent\/inbox\/spliced"/after.failure.is_none()/' $F
sh $M ../overrides/runtime/src/projection_native.rs 's/"turn\/end" \| "session\/end-seed"/"turn\/end"/' $F
echo MUTANTS-DONE
