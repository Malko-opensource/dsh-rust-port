//! Cases of packages/context/*/tests.
use super::testkit::*;
use super::time_context::{self, derive_browser_time_zone_context, render_browser_time_zone_context, reported_browser_time_zone, BrowserTimeZoneContext};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::{Context, FiberState, Plugin};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

// --- time-context/tests/time-context.spec.ts ---

/// 2026-07-14T00:00:00.000Z
const BASE: f64 = 1_783_987_200_000.0;

struct TimePlugin {
    clock: Clock,
    zone: Option<String>,
}

impl Plugin for TimePlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-time-context"
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        time_context::mount(ctx, &config, self.zone.clone(), self.clock.source())
    }
}

struct Host {
    ctx: Context,
    fiber: Arc<crate::plugin_host::Fiber>,
    clock: Clock,
    _dir: tempfile::TempDir,
}

fn host_in(config: Value, process_zone: &str) -> Host {
    let dir = scratch("time-");
    let ctx = root_at(dir.path(), HashMap::new());
    provide_projections(&ctx);
    let clock = Clock::at(BASE);
    let fiber = mount(
        &ctx,
        Arc::new(TimePlugin {
            clock: clock.clone(),
            zone: Some(process_zone.into()),
        }),
        config,
    );
    Host { ctx, fiber, clock, _dir: dir }
}

fn host(config: Value) -> Host {
    host_in(config, "UTC")
}

fn context_texts(agent: &TestAgent) -> Vec<String> {
    agent
        .snapshot()
        .iter()
        .filter(|event| event["type"] == "user/message" && event["data"]["source"]["kind"] == "time-context")
        .map(|event| event["data"]["content"][0]["text"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[tokio::test]
async fn records_turn_step_zoned_time_and_the_message_baseline() {
    let h = host(json!({"timeZone": "Asia/Shanghai"}));
    assert_eq!(h.fiber.state(), FiberState::Active, "{:?}", h.fiber.error());
    let agent = TestAgent::new("first", &h.clock);
    agent.open_turn(1, Some("Asia/Shanghai"));
    h.clock.set(BASE + 90_061_000.0);
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    let text = "Time sampled while preparing turn 1, step 1: 2026-07-15T09:01:01+08:00[Asia/Shanghai]\n\
Browser time zone for this request: Asia/Shanghai. Interpret otherwise-unqualified dates and times in this zone.\n\
Elapsed since the preceding model-visible message: 1d 1h 1m 1s.";
    assert_eq!(context_texts(&agent), vec![format!("<system-reminder>\n{text}\n</system-reminder>")]);
    let last = agent.snapshot().last().unwrap().clone();
    assert_eq!(
        last["data"]["source"],
        json!({"kind": "time-context", "form": "snapshot", "sections": [{"name": "time-context", "text": text}]})
    );
    assert_eq!(last["data"]["role"], "user");
}

#[tokio::test]
async fn reads_a_zone_from_a_user_source_without_an_rpc_id() {
    let h = host(json!({}));
    let agent = TestAgent::new("rpc-free-zone", &h.clock);
    agent.push("turn/start", json!({"turn": 1}));
    agent.user_message("turn 1", json!({"kind": "user", "clientTimeZone": "Asia/Shanghai"}));
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    assert!(context_texts(&agent)[0].contains(
        "+08:00[Asia/Shanghai]\nBrowser time zone for this request: Asia/Shanghai. Interpret otherwise-unqualified dates and times in this zone.\n"
    ));
}

#[tokio::test]
async fn reports_an_unavailable_first_step_baseline() {
    let h = host(json!({}));
    let agent = TestAgent::new("unavailable", &h.clock);
    agent.push("turn/start", json!({"turn": 1}));
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    assert!(context_texts(&agent)[0].contains("Elapsed since the preceding model-visible message: unavailable."));
}

#[tokio::test]
async fn uses_the_preceding_step_context_after_step_one_with_zero_interval() {
    let h = host(json!({"refreshIntervalMs": 0}));
    let agent = TestAgent::new("later-step", &h.clock);
    agent.open_turn(3, None);
    fire(&h.ctx, &agent, 3, 1, None).await.unwrap();
    h.clock.set(BASE + 61_000.0);
    fire(&h.ctx, &agent, 3, 2, None).await.unwrap();
    assert_eq!(
        context_texts(&agent)[1],
        "<system-reminder>\nTime sampled while preparing turn 3, step 2: 2026-07-14T00:01:01+00:00[UTC]\n\
Browser time zone for this request: unavailable. Ask the user to clarify otherwise-unqualified dates and times.\n\
Elapsed since the preceding step context: 1m 1s.\n</system-reminder>"
    );
}

#[tokio::test]
async fn formats_in_one_browser_zone_and_falls_back_for_mixed_zones() {
    let h = host(json!({"timeZone": "UTC"}));
    let resolved = TestAgent::new("browser-zone-resolved", &h.clock);
    resolved.open_turn(1, Some("America/New_York"));
    fire(&h.ctx, &resolved, 1, 1, None).await.unwrap();
    assert!(context_texts(&resolved)[0].contains(
        "2026-07-13T20:00:00-04:00[America/New_York]\nBrowser time zone for this request: America/New_York. Interpret otherwise-unqualified dates and times in this zone."
    ));
    let mixed = TestAgent::new("browser-zone-mixed", &h.clock);
    mixed.open_turn(1, Some("Asia/Shanghai"));
    mixed.user_message(
        "steering from another browser",
        json!({"kind": "user", "rpcId": "mixed-steer", "clientTimeZone": "America/New_York"}),
    );
    fire(&h.ctx, &mixed, 1, 1, None).await.unwrap();
    assert!(context_texts(&mixed)[0].contains(
        "2026-07-14T00:00:00+00:00[UTC]\nBrowser time zone for this request: mixed [\"America/New_York\",\"Asia/Shanghai\"]. Ask the user to clarify otherwise-unqualified dates and times."
    ));
}

#[tokio::test]
async fn reports_an_unavailable_later_step_baseline_at_the_turn_boundary() {
    let h = host(json!({}));
    let agent = TestAgent::new("later-step-boundary", &h.clock);
    agent.open_turn(4, None);
    fire(&h.ctx, &agent, 4, 2, None).await.unwrap();
    assert!(context_texts(&agent)[0].contains("Elapsed since the preceding step context: unavailable."));
}

#[tokio::test]
async fn injects_after_a_backward_clock_and_clamps_elapsed_to_zero() {
    let h = host(json!({"refreshIntervalMs": 60_000}));
    let agent = TestAgent::new("backward", &h.clock);
    agent.open_turn(1, None);
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    h.clock.set(BASE - 5_000.0);
    fire(&h.ctx, &agent, 1, 2, None).await.unwrap();
    let texts = context_texts(&agent);
    assert_eq!(texts.len(), 2);
    assert!(texts[1].contains("Elapsed since the preceding step context: 0s."));
}

#[tokio::test]
async fn a_shadowed_injection_after_resume_counts_at_the_exact_threshold() {
    for (config, interval) in [(json!({}), 600_000.0), (json!({"refreshIntervalMs": 1_000}), 1_000.0)] {
        let h = host(config);
        let original = TestAgent::new("seed-source", &h.clock);
        original.open_turn(1, None);
        fire(&h.ctx, &original, 1, 1, None).await.unwrap();
        original.user_message("compacted history", json!({"kind": "compaction-basic"}));
        original.push("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}));
        let resumed = TestAgent::seeded("resumed", &h.clock, original.snapshot());
        h.clock.set(BASE + interval - 1.0);
        resumed.open_turn(2, None);
        let before = resumed.snapshot().len();
        fire(&h.ctx, &resumed, 2, 1, None).await.unwrap();
        assert_eq!(resumed.snapshot().len(), before);
        assert_eq!(context_texts(&resumed).len(), 1);
        h.clock.set(BASE + interval);
        fire(&h.ctx, &resumed, 2, 2, None).await.unwrap();
        let texts = context_texts(&resumed);
        assert_eq!(texts.len(), 2);
        assert!(texts[1].contains("Elapsed since the preceding step context: unavailable."));
    }
}

#[tokio::test]
async fn applies_a_positive_interval_across_turns_per_session() {
    let h = host(json!({"refreshIntervalMs": 1_000}));
    let first = TestAgent::new("first-agent", &h.clock);
    first.open_turn(1, None);
    fire(&h.ctx, &first, 1, 1, None).await.unwrap();
    first.push("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}));
    h.clock.set(BASE + 500.0);
    first.open_turn(2, None);
    let before = first.snapshot().len();
    fire(&h.ctx, &first, 2, 1, None).await.unwrap();
    let independent = TestAgent::new("independent-agent", &h.clock);
    independent.open_turn(1, None);
    fire(&h.ctx, &independent, 1, 1, None).await.unwrap();
    assert_eq!(first.snapshot().len(), before);
    assert_eq!(context_texts(&first).len(), 1);
    assert_eq!(context_texts(&independent).len(), 1);
}

#[tokio::test]
async fn skips_an_already_aborted_submission() {
    let h = host(json!({}));
    let agent = TestAgent::new("ordering", &h.clock);
    agent.open_turn(1, None);
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    let (sender, signal) = tokio::sync::watch::channel(true);
    fire(&h.ctx, &agent, 1, 2, Some(signal)).await.unwrap();
    drop(sender);
    assert_eq!(context_texts(&agent).len(), 1);
}

#[tokio::test]
async fn defaults_to_the_process_zone_sampled_at_load() {
    let h = host_in(json!({}), "Asia/Shanghai");
    let agent = TestAgent::new("system-zone", &h.clock);
    agent.open_turn(1, None);
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    assert!(context_texts(&agent)[0].contains("2026-07-14T08:00:00+08:00[Asia/Shanghai]"));
}

#[test]
fn fails_loud_for_an_invalid_zone_or_refresh_interval() {
    let h = host(json!({"timeZone": "Not/A_Real_Zone"}));
    assert_eq!(h.fiber.state(), FiberState::Failed);
    assert_eq!(h.fiber.error().unwrap(), "time-context: invalid IANA timeZone \"Not/A_Real_Zone\"");
    for value in [json!(-1), json!(0.5), json!(9_007_199_254_740_992.0_f64)] {
        let h = host(json!({"refreshIntervalMs": value}));
        assert_eq!(h.fiber.state(), FiberState::Failed);
        assert!(h.fiber.error().unwrap().starts_with("time-context: refreshIntervalMs must be a non-negative safe integer"));
    }
    for value in [f64::INFINITY, f64::NAN] {
        assert!(time_context::validate_refresh_interval(value).is_err());
    }
}

#[tokio::test]
async fn removes_its_listener_when_the_fiber_disposes() {
    let h = host(json!({}));
    let agent = TestAgent::new("dispose", &h.clock);
    agent.open_turn(1, None);
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    h.fiber.stop(&h.ctx);
    fire(&h.ctx, &agent, 1, 2, None).await.unwrap();
    assert_eq!(context_texts(&agent).len(), 1);
}

#[tokio::test]
async fn retains_invalid_zones_without_validating_throttled_or_rejected_requests() {
    let h = host(json!({"refreshIntervalMs": 1000}));
    let agent = TestAgent::new("browser-refusal-timing", &h.clock);
    agent.open_turn(1, Some("UTC"));
    fire(&h.ctx, &agent, 1, 1, None).await.unwrap();
    agent.user_message("", json!({"kind": "user", "rpcId": "invalid", "clientTimeZone": "+08:00"}));
    h.clock.set(BASE + 500.0);
    fire(&h.ctx, &agent, 1, 2, None).await.unwrap();
    h.clock.set(BASE + 1000.0);
    let reject = h
        .ctx
        .on::<AgentPreStep>(Arc::new(|_: Arc<PreStep>, _: PreStepNext| {
            Box::pin(async { Ok(PreStepDecision::Reject) })
        }))
        .unwrap();
    fire(&h.ctx, &agent, 1, 2, None).await.unwrap();
    reject.dispose();
    assert_eq!(
        fire(&h.ctx, &agent, 1, 2, None).await.unwrap_err(),
        "browser time zone must be canonical UTC or IANA Area/Location: \"+08:00\""
    );
    assert_eq!(context_texts(&agent).len(), 1);
}

// --- time-context/tests/request-zone.spec.ts ---

fn browser(zone: &str) -> Value {
    json!({"role": "user", "content": [{"type": "text", "text": zone}], "source": {"kind": "user", "rpcId": format!("rpc-{zone}"), "clientTimeZone": zone}})
}

#[test]
fn derives_missing_unique_and_sorted_mixed_zones() {
    let plugin = json!({"role": "user", "content": [], "source": {"kind": "test"}});
    assert_eq!(derive_browser_time_zone_context(&[plugin], &[]).unwrap(), BrowserTimeZoneContext::Missing);
    assert_eq!(
        derive_browser_time_zone_context(&[browser("Asia/Shanghai"), browser("Asia/Shanghai")], &[]).unwrap(),
        BrowserTimeZoneContext::Resolved("Asia/Shanghai".into())
    );
    assert_eq!(
        derive_browser_time_zone_context(&[browser("Asia/Shanghai"), browser("America/New_York")], &[]).unwrap(),
        BrowserTimeZoneContext::Mixed(vec!["America/New_York".into(), "Asia/Shanghai".into()])
    );
}

#[test]
fn reads_a_string_client_zone_from_any_user_source() {
    let user = |source: Value| json!({"role": "user", "content": [], "source": source});
    assert_eq!(reported_browser_time_zone(&user(json!({"kind": "user", "rpcId": "rpc", "clientTimeZone": "Asia/Shanghai"}))).as_deref(), Some("Asia/Shanghai"));
    assert_eq!(reported_browser_time_zone(&user(json!({"kind": "user", "clientTimeZone": "Europe/London"}))).as_deref(), Some("Europe/London"));
    assert_eq!(reported_browser_time_zone(&user(json!({"kind": "user", "rpcId": "rpc"}))), None);
    assert_eq!(reported_browser_time_zone(&user(json!({"kind": "user"}))), None);
    assert_eq!(reported_browser_time_zone(&user(json!({"kind": "retry", "rpcId": "rpc", "clientTimeZone": "Asia/Shanghai"}))), None);
    assert_eq!(
        derive_browser_time_zone_context(&[user(json!({"kind": "user", "clientTimeZone": "Europe/London"})), browser("Europe/London")], &[]).unwrap(),
        BrowserTimeZoneContext::Resolved("Europe/London".into())
    );
}

#[test]
fn keeps_the_exact_refusal_for_every_unusable_zone() {
    let refusal = |zone: &str| derive_browser_time_zone_context(&[browser(zone)], &[]).unwrap_err();
    assert_eq!(refusal(""), "browser time zone must be canonical UTC or IANA Area/Location: \"\"");
    assert_eq!(refusal("+08:00"), "browser time zone must be canonical UTC or IANA Area/Location: \"+08:00\"");
    assert_eq!(refusal(" UTC"), "browser time zone must be canonical UTC or IANA Area/Location: \" UTC\"");
    assert_eq!(refusal("Etc/UTC"), "browser time zone must be canonical: \"Etc/UTC\"");
    assert_eq!(refusal("Not/A_Real_Zone"), "browser time zone is unsupported: \"Not/A_Real_Zone\"");
    assert!(derive_browser_time_zone_context(&[browser("Asia/Shanghai"), browser("Not/A_Real_Zone")], &[])
        .unwrap_err()
        .contains("browser time zone is unsupported"));
}

#[test]
fn combines_committed_zones_with_proposed_messages_before_validation() {
    assert_eq!(
        derive_browser_time_zone_context(&[browser("America/New_York")], &["Asia/Shanghai".into()]).unwrap(),
        BrowserTimeZoneContext::Mixed(vec!["America/New_York".into(), "Asia/Shanghai".into()])
    );
    assert_eq!(
        derive_browser_time_zone_context(&[browser("Not/A_Real_Zone")], &["+08:00".into()]).unwrap_err(),
        "browser time zone must be canonical UTC or IANA Area/Location: \"+08:00\""
    );
}

#[test]
fn renders_one_policy_for_every_context() {
    assert!(render_browser_time_zone_context(&BrowserTimeZoneContext::Resolved("Asia/Shanghai".into()))
        .contains("Interpret otherwise-unqualified dates and times in this zone."));
    assert!(render_browser_time_zone_context(&BrowserTimeZoneContext::Mixed(vec!["America/New_York".into(), "Asia/Shanghai".into()]))
        .contains("mixed [\"America/New_York\",\"Asia/Shanghai\"]"));
    assert!(render_browser_time_zone_context(&BrowserTimeZoneContext::Missing).contains("unavailable"));
}

#[test]
fn formats_historical_offsets_with_seconds_like_intl() {
    // Recorded with Node: TZ=Asia/Shanghai at 1890-07-14T00:00:00Z → GMT+08:05:43.
    let zone = time_context::resolve_zone("Asia/Shanghai").unwrap();
    let ms = -2_507_760_000_000.0;
    assert!(time_context::format_timestamp(ms, &zone.rules, &zone.name).ends_with("+08:05:43[Asia/Shanghai]"));
}

// ctx1: explicit display zones resolve as `Intl.DateTimeFormat` does.
// Recorded with Node 26 (work/zone-probe.mjs) at 2026-01-02T03:04:05Z.
#[test]
fn resolves_explicit_display_zones_like_intl() {
    let ms = 1_767_323_045_000.0;
    let text = |zone: &str| {
        let config = time_context::TimeContextConfig::parse(&json!({"timeZone": zone}), None).map_err(|e| e)?;
        Ok::<String, String>(time_context::format_timestamp(ms, &config.fallback.rules, &config.fallback.name))
    };
    for (zone, expected) in [
        ("+08:00", "2026-01-02T11:04:05+08:00[+08:00]"),
        ("-0530", "2026-01-01T21:34:05-05:30[-05:30]"),
        ("+08", "2026-01-02T11:04:05+08:00[+08:00]"),
        ("\u{2212}08:00", "2026-01-01T19:04:05-08:00[-08:00]"),
        ("-00:00", "2026-01-02T03:04:05+00:00[+00:00]"),
        ("+14:00", "2026-01-02T17:04:05+14:00[+14:00]"),
        ("utc", "2026-01-02T03:04:05+00:00[UTC]"),
        ("asia/seoul", "2026-01-02T12:04:05+09:00[Asia/Seoul]"),
        ("Asia/Calcutta", "2026-01-02T08:34:05+05:30[Asia/Calcutta]"),
    ] {
        assert_eq!(text(zone).unwrap(), expected, "{zone}");
    }
    for zone in [":UTC", "+24:00", "+08:60", "+8", "+08:5", "+08:00:00", "Z", "Nowhere/Zone", " UTC"] {
        assert_eq!(text(zone).unwrap_err(), format!("time-context: invalid IANA timeZone {}", json!(zone)), "{zone}");
    }
    // A process zone the database does not know: UTC rules labelled `undefined`
    // (Node: TZ=Nowhere/Zone → `2026-01-02T03:04:05+00:00[undefined]`).
    let config = time_context::TimeContextConfig::parse(&json!({}), Some("Nowhere/Zone".into())).unwrap();
    assert_eq!(time_context::format_timestamp(ms, &config.fallback.rules, &config.fallback.name), "2026-01-02T03:04:05+00:00[undefined]");
}

// --- file-reference/tests and file-reference-local/tests/search.spec.ts ---

#[test]
fn maps_windows_zone_keys_through_cldr_001() {
    // Rows identical to ICU 79's `windowsZones` 001 rows (checked against
    // experimental/liveshare_protocol/js_date_windows_zones.rs).
    assert_eq!(time_context::windows_iana_name("Korea Standard Time"), Some("Asia/Seoul"));
    assert_eq!(time_context::windows_iana_name("korea standard TIME"), Some("Asia/Seoul"));
    assert_eq!(time_context::windows_iana_name("AUS Eastern Standard Time"), Some("Australia/Sydney"));
    assert_eq!(time_context::windows_iana_name("Central Standard Time (Mexico)"), Some("America/Mexico_City"));
    assert_eq!(time_context::windows_iana_name("Dateline Standard Time"), Some("Etc/GMT+12"));
    assert_eq!(time_context::windows_iana_name("Nowhere Standard Time"), None);
}

mod file_reference_cases {
    use super::super::file_reference::*;
    use crate::plugin_host::registries::never;
    use std::path::Path;

    fn c(path: &str, kind: CandidateKind) -> FileReferenceCandidate {
        FileReferenceCandidate { path: path.into(), kind }
    }
    use CandidateKind::{Directory as D, File as F};

    fn workspace() -> tempfile::TempDir {
        let root = crate::plugins::context::testkit::scratch("dsh-file-autocomplete-");
        let p = root.path();
        for dir in ["src", "docs", ".hidden", "node_modules/ignored-package"] {
            std::fs::create_dir_all(p.join(dir)).unwrap();
        }
        for (file, text) in [
            ("README.md", "readme"),
            ("src/tui.spec.ts", "test"),
            ("src/terminal-view.ts", "view"),
            ("docs/design notes.md", "design"),
            (".hidden/secret.txt", "hidden"),
            ("node_modules/ignored-package/index.js", "ignored"),
        ] {
            std::fs::write(p.join(file), text).unwrap();
        }
        crate::plugins::context::testkit::link_file(&p.join("src/tui.spec.ts"), &p.join("linked-test.ts"));
        root
    }

    fn search(root: &Path, max_results: usize, max_entries: usize, excluded: &[&str]) -> WorkspaceFileSearch {
        WorkspaceFileSearch::new(
            &root.to_string_lossy(),
            FileSearchConfig {
                max_results,
                max_entries,
                excluded_directories: excluded.iter().map(|s| s.to_string()).collect(),
            },
        )
    }

    #[test]
    fn recognizes_boundary_and_quoted_mentions() {
        assert_eq!(
            active_at_token("@src/tu", 7),
            Some(ActiveAtToken { prefix: "@src/tu".into(), query: "src/tu".into(), quoted: false })
        );
        assert_eq!(
            active_at_token("read @\"docs/design n", 20),
            Some(ActiveAtToken { prefix: "@\"docs/design n".into(), query: "docs/design n".into(), quoted: true })
        );
        assert_eq!(active_at_token("mail a@b.test", 13), None);
        assert_eq!(active_at_token("done @src/x\" next", 17), None);
        // Recorded with Node 26 (`activeAtToken(line, line.length)`).
        let plain = |prefix: &str, query: &str| Some(ActiveAtToken { prefix: prefix.into(), query: query.into(), quoted: false });
        let utf16 = |line: &str| line.encode_utf16().count();
        for (line, expected) in [
            ("x @a@b", plain("@a@b", "a@b")),
            ("@a@b", plain("@a@b", "a@b")),
            ("a\u{85}@b", None),
            ("\u{feff}@b", plain("@b", "b")),
            ("@\"a\"@b", plain("@\"a\"@b", "\"a\"@b")),
            ("x \u{2028}@q", plain("@q", "q")),
            ("@a\u{85}b", plain("@a\u{85}b", "a\u{85}b")),
        ] {
            assert_eq!(active_at_token(line, utf16(line)), expected, "{line:?}");
        }
        // `subsequenceScore` advances one UTF-16 unit after a match (Node 26).
        use super::super::file_reference::subsequence;
        assert_eq!(subsequence("\u{1F600}a", "\u{1F600}a"), Some(99));
        assert_eq!(subsequence("x\u{1F600}yz", "\u{1F600}z"), Some(97));
        assert_eq!(subsequence("ab", "ab"), Some(100));
        assert_eq!(subsequence("a\u{1F600}\u{1F600}", "\u{1F600}\u{1F600}"), Some(98));
        let file = |path: &str, kind| FileReferenceCandidate { path: path.into(), kind };
        assert_eq!(format_file_mention(&file("a\u{feff}b", CandidateKind::File), false).as_deref(), Some("@\"a\u{feff}b\""));
        assert_eq!(format_file_mention(&file("a\u{3000}b", CandidateKind::Directory), false).as_deref(), Some("@\"a\u{3000}b/"));
    }

    #[test]
    fn formats_files_directories_quotes_and_rejects_unsafe_values() {
        assert_eq!(format_file_mention(&c("src/index.ts", F), false).as_deref(), Some("@src/index.ts"));
        assert_eq!(format_file_mention(&c("src", D), false).as_deref(), Some("@src/"));
        assert_eq!(format_file_mention(&c("docs/design notes.md", F), false).as_deref(), Some("@\"docs/design notes.md\""));
        assert_eq!(format_file_mention(&c("docs/design notes", D), false).as_deref(), Some("@\"docs/design notes/"));
        assert_eq!(format_file_mention(&c("README.md", F), true).as_deref(), Some("@\"README.md\""));
        assert_eq!(format_file_mention(&c("bad\nname", F), false), None);
        assert_eq!(format_file_mention(&c("bad \"name\".md", F), false), None);
        assert_eq!(format_file_mention(&c("bad\"name.md", F), false), None);
    }

    #[test]
    fn lists_live_directory_levels_and_filters_hidden_and_excluded_entries() {
        let root = workspace();
        let files = search(root.path(), 20, 10_000, &[".git", "node_modules"]);
        let s = never();
        assert_eq!(files.list("", &s).unwrap(), vec![c("docs", D), c("src", D), c("README.md", F)]);
        assert_eq!(files.list("src/", &s).unwrap(), vec![c("src/terminal-view.ts", F), c("src/tui.spec.ts", F)]);
        assert_eq!(files.list("src/ts", &s).unwrap(), vec![c("src/tui.spec.ts", F), c("src/terminal-view.ts", F)]);
        assert_eq!(files.list("docs/design n", &s).unwrap(), vec![c("docs/design notes.md", F)]);
        assert_eq!(files.list("node_modules/", &s).unwrap(), vec![]);
        assert_eq!(files.list(".hidden/", &s).unwrap(), vec![c(".hidden/secret.txt", F)]);
        // The query's `\` separators become `/` before listing, so on Windows the
        // candidates name the directory with `/` throughout.
        let absolute = format!("{}/", root.path().join("src").to_string_lossy().replace('\\', "/"));
        assert_eq!(
            files.list(&format!("{absolute}tui"), &s).unwrap(),
            vec![c(&format!("{absolute}tui.spec.ts"), F), c(&format!("{absolute}terminal-view.ts"), F)]
        );
        assert_eq!(files.list("~/.dsh-file-autocomplete-missing/", &s).unwrap(), vec![]);
        assert_eq!(files.list("../", &s).unwrap(), vec![]);
        assert_eq!(files.list("README.md/", &s).unwrap(), vec![]);
    }

    #[test]
    fn containment_uses_the_given_separator_for_every_component() {
        // POSIX `relative` output.
        assert_eq!(contained_segments("src/deep", "/", false), Some(vec!["src", "deep"]));
        assert_eq!(contained_segments("../sibling", "/", false), None);
        assert_eq!(contained_segments("..", "/", false), None);
        assert_eq!(contained_segments("..foo/x", "/", false), Some(vec!["..foo", "x"]));
        // Win32 `relative` output: `..\\sibling` leaves the root, and each
        // intermediate component is walked (and link-checked) on its own.
        assert_eq!(contained_segments("..\\sibling", "\\", false), None);
        assert_eq!(contained_segments("link\\deeper", "\\", false), Some(vec!["link", "deeper"]));
        assert_eq!(contained_segments("D:\\other", "\\", true), None);
    }

    #[test]
    fn does_not_traverse_directory_symlinks_during_direct_completion() {
        let root = workspace();
        let outside = crate::plugins::context::testkit::scratch("dsh-file-autocomplete-outside-");
        std::fs::write(outside.path().join("outside-secret.txt"), "secret").unwrap();
        if !crate::plugins::context::testkit::link_dir(outside.path(), &root.path().join("escape")) {
            // A junction is not a symbolic link here, as in Node: not this case.
            return;
        }
        let files = search(root.path(), 20, 10_000, &[".git", "node_modules"]);
        assert_eq!(files.list("escape/", &never()).unwrap(), vec![]);
        assert_eq!(files.list("escape/outside", &never()).unwrap(), vec![]);
    }

    #[test]
    fn ranks_basename_and_subsequence_fuzzy_matches() {
        let root = workspace();
        std::fs::write(root.path().join("src/tspc-helper.ts"), "helper").unwrap();
        let files = search(root.path(), 2, 10_000, &[".git", "node_modules"]);
        let s = never();
        assert_eq!(files.list("tspc", &s).unwrap(), vec![c("src/tspc-helper.ts", F), c("src/tui.spec.ts", F)]);
        assert_eq!(files.list("README.md", &s).unwrap(), vec![c("README.md", F)]);
        assert_eq!(files.list("terminal", &s).unwrap(), vec![c("src/terminal-view.ts", F)]);
        // A basename prefix (900) outranks a basename substring (700).
        std::fs::write(root.path().join("src/xterm.ts"), "x").unwrap();
        let fresh = search(root.path(), 20, 10_000, &[".git", "node_modules"]);
        assert_eq!(fresh.list("term", &s).unwrap(), vec![c("src/terminal-view.ts", F), c("src/xterm.ts", F)]);
        assert_eq!(files.list("secret", &s).unwrap(), vec![]);
        assert_eq!(files.list(".hidden", &s).unwrap(), vec![c(".hidden", D), c(".hidden/secret.txt", F)]);
    }

    #[test]
    fn serves_an_invalidated_index_until_its_replacement_lands() {
        let root = workspace();
        let files = search(root.path(), 20, 10_000, &[".git", "node_modules"]);
        let s = never();
        assert_eq!(files.list("fresh-file", &s).unwrap(), vec![]);
        std::fs::write(root.path().join("fresh-file.ts"), "fresh").unwrap();
        assert_eq!(files.list("fresh-file", &s).unwrap(), vec![]);
        files.invalidate();
        // The stale entries answer this query; the rebuild runs behind it.
        assert_eq!(files.list("fresh-file", &s).unwrap(), vec![]);
        // `vi.waitFor`: the replacement swaps in.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while files.list("fresh-file", &s).unwrap() != vec![c("fresh-file.ts", F)] {
            assert!(std::time::Instant::now() < deadline, "the refreshed index never landed");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        files.dispose();
        assert_eq!(files.list("fresh-file", &s).unwrap(), vec![]);
        files.dispose();
    }

    #[test]
    fn enforces_the_entry_cap_and_excluded_outputs() {
        let root = workspace();
        let files = search(root.path(), 20, 2, &[".git", "node_modules"]);
        // The index holds `.hidden` and `README.md` only.
        assert_eq!(files.list("e", &never()).unwrap(), vec![c("README.md", F)]);
        let root = crate::plugins::context::testkit::scratch("dsh-file-autocomplete-");
        for (file, text) in [("src/index.ts", "s"), ("dist/index.js", "d"), ("lib/gem.rb", "l")] {
            let path = root.path().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let defaults = FileSearchConfig::parse(&serde_json::json!({})).unwrap();
        let files = WorkspaceFileSearch::new(&root.path().to_string_lossy(), defaults);
        assert_eq!(files.list("index", &never()).unwrap(), vec![c("src/index.ts", F)]);
        assert_eq!(files.list("gem", &never()).unwrap(), vec![c("lib/gem.rb", F)]);
    }

    #[test]
    fn cancels_callers_and_validates_limits() {
        let root = workspace();
        let files = search(root.path(), 20, 10_000, &[]);
        let (_sender, signal) = tokio::sync::watch::channel(true);
        assert!(files.list("x", &signal).is_err());
        assert_eq!(files.list("missing/", &never()).unwrap(), vec![]);
        for (config, message) in [
            (serde_json::json!({"maxResults": 0}), "$.maxResults expected number >= 1 but got 0"),
            (serde_json::json!({"maxEntries": 1.5}), "$.maxEntries expected number multiple of 1 but got 1.5"),
            (serde_json::json!({"excludedDirectories": ["a/b"]}), "file-reference-local: excludedDirectories entries must be non-empty directory basenames"),
        ] {
            assert_eq!(FileSearchConfig::parse(&config).unwrap_err(), message);
        }
    }
}

// --- file-reference-local/tests/service.spec.ts (prompt guidance) ---
mod file_reference_prompt {
    use super::super::file_reference::{FILE_REFERENCE_PROMPT, FILE_REFERENCE_RETIREMENT};
    use super::*;
    use crate::plugin_host::loader::Catalog;
    use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
    use crate::plugin_host::registries::AgentRef;
    use crate::plugins::agent_loop::Agents;

    fn host(dir: &std::path::Path, with_prompt: bool) -> Context {
        let ctx = root_at(dir, HashMap::new());
        let sessions = dir.join("sessions").to_string_lossy().into_owned();
        let mount = |name: &str, config: Value| {
            let plugin = crate::plugins::NativeCatalog.resolve(&ctx, name).unwrap();
            let fiber = ctx.plugin(plugin, config, Default::default()).unwrap();
            assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
        };
        mount("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": sessions, "compression": "none"}));
        for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-agent-loop", "@deepseek-ai/dsh-tools"] {
            mount(name, json!({}));
        }
        if with_prompt {
            mount("@deepseek-ai/dsh-system-prompt", json!({}));
            mount("@deepseek-ai/dsh-working-directory", json!({}));
        } else {
            // The original case provides a stub working directory.
            ctx.provide("workingDirectory", Arc::new(()), None).unwrap();
        }
        ctx
    }

    async fn create(ctx: &Context, dir: &std::path::Path, id: &str) -> AgentRef {
        let agents = ctx.get::<Agents>("agents").unwrap();
        agents.create(id, &dir.to_string_lossy(), "mock", "mock").await.unwrap()
    }

    fn sections(ctx: &Context, agent: &AgentRef) -> Vec<(String, String)> {
        let prompt = ctx.get::<SystemPrompt>("systemPrompt").unwrap();
        let context = AssembleContext { agent: Some(agent.clone()), provider: "mock".into(), model: "mock".into() };
        let assembly = prompt.assemble(&context).unwrap();
        assembly.sections.into_iter().map(|section| (section.name, section.text)).collect()
    }

    fn mount_local(ctx: &Context) -> Arc<crate::plugin_host::Fiber> {
        let plugin = crate::plugins::context::plugin("@deepseek-ai/dsh-file-reference-local").unwrap();
        let fiber = mount(ctx, plugin, json!({}));
        assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
        fiber
    }

    fn guidance() -> (String, String) {
        ("context:file-reference".to_owned(), FILE_REFERENCE_PROMPT.to_owned())
    }

    #[tokio::test]
    async fn installs_file_reference_guidance_for_existing_agents_and_removes_it_on_unload() {
        let dir = scratch("file-reference-prompt-");
        let ctx = host(dir.path(), true);
        let agent = create(&ctx, dir.path(), "existing").await;
        let fiber = mount_local(&ctx);
        assert!(sections(&ctx, &agent).contains(&guidance()));
        // Agents announced after the service get it too.
        let later = create(&ctx, dir.path(), "later").await;
        assert!(sections(&ctx, &later).contains(&guidance()));
        fiber.stop_and_settle(&ctx).await;
        assert!(!sections(&ctx, &agent).contains(&guidance()));
        assert!(!sections(&ctx, &later).contains(&guidance()));
        // The agent whose assembly captured the section is told it retired.
        let prompt = ctx.get::<SystemPrompt>("systemPrompt").unwrap();
        let context = AssembleContext { agent: Some(agent.clone()), provider: "mock".into(), model: "mock".into() };
        let retired: Vec<(String, String)> = prompt
            .assemble(&context)
            .unwrap()
            .admission
            .into_iter()
            .filter(|section| section.retire)
            .map(|section| (section.name, section.text))
            .collect();
        assert_eq!(retired, [("context:file-reference".to_owned(), FILE_REFERENCE_RETIREMENT.to_owned())]);
    }

    #[tokio::test]
    async fn defers_guidance_until_the_prompt_service_becomes_available() {
        let dir = scratch("file-reference-deferred-");
        let ctx = host(dir.path(), false);
        let _fiber = mount_local(&ctx);
        let agent = create(&ctx, dir.path(), "deferred").await;
        let plugin = crate::plugins::NativeCatalog.resolve(&ctx, "@deepseek-ai/dsh-system-prompt").unwrap();
        let prompt = ctx.plugin(plugin, json!({}), Default::default()).unwrap();
        assert_eq!(prompt.state(), FiberState::Active, "{:?}", prompt.error());
        assert!(sections(&ctx, &agent).contains(&guidance()));
    }
}
