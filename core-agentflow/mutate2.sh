#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check, round 2: break the blocker fixes in a copy, build, run, restore the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; A=$C/runtime/src/plugins/agentflow
rm $A && cp -R $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow $A
perl -pi -e 's/let _ = self\.session\.append\("compaction\/end", data, None, SurfaceOp::None\);/let _ = data;/' $A/compaction_basic.rs
perl -pi -e 's/\(!empty\)\.then\(\|\| message\.clone\(\)\)/Some(message.clone())/' $A/interim_host.rs
perl -pi -e 's/                if partial\.block\.is_none\(\) \{\n/                if true {\n/' $A/assembler.rs
perl -pi -e 's/Value::Number\(number\) => out\.push_str\(&js_number_string\(number\.as_f64\(\)\.unwrap_or\(f64::NAN\)\)\),/Value::Number(number) => out.push_str(&number.to_string()),/' $A/repeat_tool_reminder.rs
perl -pi -e 's/            let _guard = self\.mutation\.enter\(\);/            let _guard = ();/' $A/goal.rs
diff -r $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow $A | grep -c "^<"
cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $C/mutate2-build.log 2>&1
rm -rf $A && ln -s $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow $A
# The copy was newer than the sources: touch them so the next build is not a stale no-op.
touch $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow/*.rs
grep -E "^error" $C/mutate2-build.log | head -3
perl -e 'alarm 150; exec @ARGV' $C/target/debug/deps/ported_runtime-7723501884133dec agentflow 2>&1 | grep -E "FAILED|test result"
