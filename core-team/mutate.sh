#!/bin/sh
# Mutation check, one batch per run: ./mutate.sh A|B|C. Applies the batch's
# mutants to runtime/src/plugins/team (backups in mut-backup/), runs the
# team tests, restores every file byte for byte (cmp) and prints which
# expected test failed. Each mutant names the test that must catch it.
set -u
C=$(cd "$(dirname "$0")" && pwd -P); T=$C/runtime/src/plugins/team; B=$C/mut-backup
export PATH=$HOME/.cargo/bin:/opt/homebrew/bin:$PATH
rm -rf "$B"; mkdir -p "$B"; cp "$T"/*.rs "$B"/
m() { # file perl-expr expected-test
  before=$(cksum < "$T/$1"); perl -0pi -e "$2" "$T/$1"
  [ "$(cksum < "$T/$1")" = "$before" ] && echo "NOT APPLIED: $1 $2"
  echo "$3" >> "$C/mut-expected.txt"
}
: > "$C/mut-expected.txt"
case "$1" in
A)
  m projection.rs 's/if event\["seq"\]\.as_f64\(\)\.unwrap_or\(0\.0\) < state\.inherited_event_count as f64 \{/if false {/' an_ordinary_fork_is_a_new_team
  m validation.rs "s/&& bytes\[1\] == b':'/\&\& false/" write_scopes_and_required_text_match_the_original
  m task_view.rs 's/left\.strip_prefix\(right\)\.is_some_and\(\|rest\| rest\.starts_with\(.\/.\)\)/left.strip_prefix(right).is_some()/' projection_folds_match_the_original
  m task_view.rs 's/ready: task\.status == TaskStatus::Pending && task_ready/ready: task_ready/' results_are_compact_json_with_owner_names
  ;;
B)
  m task_board.rs 's/if current\.status != TaskStatus::Pending \{/if false {/' blocked_claims_report_their_reason
  m task_board.rs 's/let name = self\.tree\.self_name\(caller\)\?;\n                owner_last = true;/let name = self.tree.self_name(caller)?;/' appended_task_records_keep_the_original_shape
  m journal.rs 's/let _ = prior\.await;/drop(prior);/' concurrent_commits_are_serialized_in_call_order
  m journal.rs 's/Ok\(true\) => return Ok\(\(\)\),/Ok(_) => return Ok(()),/' a_flush_without_a_durability_listener_is_unconfirmed
  m projection.rs 's/if state\.failure\.is_some\(\) \|\| kind != "team\/task" \{/if kind != "team\/task" {/' projection_folds_match_the_original
  m task_board.rs 's/entry\["kind"\] != "diagnostic" && //' deep_descendants_are_assignable_and_rosters_are_not
  ;;
C)
  m service.rs 's/if self\.is_enabled\(&root\)\? != enabled \{/if true {/' a_failed_mode_flush_keeps_the_selection_and_retries_without_duplicates
  m tool.rs 's/task\.owner_id\.is_none\(\) == unowned/task.owner_id.is_some() == unowned/' filters_pagination_and_argument_errors
  m types.rs 's/self\.owner_name\.clone\(\)\.unwrap_or_else\(\|\| owner\.clone\(\)\)/owner.clone()/' saved_owner_names_need_no_discovery
  m tool.rs 's/Err\(error\) if error\.subagent_code\(\) == Some\(SubagentErrorCode::Unauthorized\) => Ok\(false\),\n//' an_unavailable_root_hides_the_tools_and_other_failures_propagate
  m task_board.rs 's/\/\/ The transaction queue may outlive its caller\.\n        self\.tree\.root_of\(caller\)\?;//' queued_work_of_a_stopped_caller_is_rejected
  m service.rs 's/ \|\| agent\.header\(\)\["origin"\] == "subagent"//' default_initialization_enables_only_new_roots_without_a_selection
  m tool.rs 's/for existing in tools\.definitions\(\) \{/for existing in Vec::<ToolDefinition>::new() {/' removed_keys_and_global_collisions_fail_the_plugin
  m tool.rs 's/if event\["type"\] == "team\/mode" \{/if event["type"] == "team\/xmode" {/' mounted_packages_serve_a_real_root
  ;;
*) echo "usage: $0 A|B|C"; exit 2;;
esac
cd "$C/runtime" && "$C/../integrator/cargo-q.sh" test --offline --lib --message-format short plugins::team > "$C/mutate-$1.log" 2>&1
cp "$B"/*.rs "$T"/
for f in "$B"/*.rs; do cmp -s "$f" "$T/$(basename "$f")" || echo "RESTORE FAILED: $f"; done
grep -E "^error" "$C/mutate-$1.log" | head -5
while read -r t; do
  if grep -q "$t \.\.\. FAILED" "$C/mutate-$1.log"; then echo "caught: $t"; else echo "SURVIVED: $t"; fi
done < "$C/mut-expected.txt"
grep -E "^test result" "$C/mutate-$1.log"
