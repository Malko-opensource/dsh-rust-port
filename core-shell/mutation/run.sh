#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Run each env-gated mutant against its target tests on the already built test binary.
cd $DSH_FACTORY/dsh-rust-port-checks/core-shell/runtime
BIN=$(ls -t target/debug/deps/ported_runtime-* | grep -v '\.d$' | head -1)
echo "binary: $BIN"
run() {
  n=$1; shift
  for t in "$@"; do
    SHELL_MUTANT=$n perl -e 'alarm 60; exec @ARGV' "$BIN" --exact "plugins::shell::$t" > ../mutation/m$n.$(echo $t | tr ':' '_').log 2>&1
    rc=$?
    if [ $rc -eq 0 ]; then echo "M$n $t: SURVIVED"; else echo "M$n $t: caught (rc $rc)"; fi
  done
}
run 1 subprocess::tests::disposal_cannot_miss_a_child_launched_just_before_it
run 2 subprocess::tests::a_range_that_exits_while_output_drains_stays_owned_until_done
run 3 subprocess::tests::no_chunk_lands_after_the_result_is_published
run 4 collector::tests::refuses_chunks_after_the_stream_was_sealed subprocess::tests::no_chunk_lands_after_the_result_is_published
run 5 tool_jobs::flow_tests::a_refused_foreign_kill_does_not_swallow_the_owners_settlement tool_jobs::flow_tests::a_failed_cancellation_does_not_swallow_the_settlement
run 6 mounted_tests::controllers_and_subscriptions_are_scoped_to_their_receiver
run 7 mounted_tests::disposing_an_agent_awaits_its_job_teardown_before_the_writer_closes
run 8 mounted_tests::a_notice_newer_than_the_read_snapshot_is_kept
run 9 mounted_tests::an_inbox_listener_can_read_the_job_its_notice_announces
run 10 mounted_tests::a_first_registration_racing_scope_unload_admits_no_job
run 11 subprocess::tests::windows_lookup_matches_the_job_launcher_search
run 12 tool_jobs::flow_tests::a_read_that_saw_the_job_finished_is_its_delivery
run 13 tool_bash::flow_tests::a_failed_spawn_is_a_coded_error_and_leaves_no_job mounted_tests::a_failed_call_records_its_error_identity
run 14 tool_bash::flow_tests::foreground_results_render_like_the_original tool_bash::flow_tests::background_runs_stream_into_the_job_and_settle tool_jobs::flow_tests::reads_lists_and_kills_background_jobs
run 15 mounted_tests::the_producer_limit_bounds_results_decided_before_dispatch
run 16 sandbox_exec::tests::a_foreground_runner_failure_fails_closed_and_outranks_denial sandbox_exec::tests::the_pwsh_twin_fails_closed_on_a_runner_refusal
run 17 sandbox_exec::tests::reports_caller_cancellation_when_a_failed_launch_result_is_read_after_abort sandbox_exec::tests::preserves_cancellation_when_a_pending_subprocess_launch_later_rejects
run 18 sandbox_exec::tests::stamps_a_settled_background_denial
run 19 sandbox_exec::tests::danger_full_access_runs_unwrapped_and_stamps_nothing_at_settle sandbox_exec::tests::the_pwsh_twin_bypasses_confinement_under_danger_full_access
run 20 sandbox_exec::tests::cancels_while_confinement_is_pending_without_spawning
run 21 subprocess::tests::job_exit_codes_keep_their_unsigned_value
run 22 tool_jobs::flow_tests::a_caller_aborted_wait_is_an_abort_error tool_bash::flow_tests::a_launch_rejected_by_the_callers_abort_is_an_abort_error
run 23 mounted_tests::a_preset_mount_serves_the_agents_composed_under_it
run 24 tool_bash::flow_tests::a_launch_rejected_by_the_callers_abort_is_an_abort_error
run 25 tool_jobs::flow_tests::a_coded_wait_failure_keeps_its_identity_after_the_caller_aborted
run 26 tool_persistent::tests::cancels_work_resets_the_shell_and_releases_a_queued_call
run 27 tool_persistent::tests::resets_a_cached_shell_after_start_send_fails
run 28 tool_persistent::tests::settles_cancellation_during_the_first_spawn_and_releases_queued_work
run 29 tool_persistent::tests::pwsh_accepts_ascii_padded_completion_status
run 30 tool_persistent::tests::assembles_retained_output_across_backward_scrollback_pages
run 31 tool_persistent::tests::cancels_and_awaits_a_pending_shell_spawn_when_the_plugin_is_disposed
run 32 tool_persistent::tests::fails_initialization_and_closes_the_unusable_shell
run 33 tool_persistent::tests::registers_a_configurable_schema_and_reuses_one_owner_shell
