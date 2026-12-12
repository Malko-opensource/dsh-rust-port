#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
F='plugins::session_host'
sh $M history.rs 's/(Address::Session \{ \.\. \} => \{\n\s+if) header/$1 false \&\& header/' $F
sh $M commands.rs 's/if title\.0\.is_empty\(\)/if false/' $F
sh $M session_query/documents.rs 's/query\.replace\([^)]*\)/query.to_string()/' $F
sh $M follow.rs 's/count\.map_or\(available, \|count\| count\.min\(available\)\)/count.map_or(available, |_| available)/' $F
echo MUTANTS-DONE
