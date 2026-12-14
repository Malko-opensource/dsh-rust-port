//! `session/search`: the Host loop (ports of session-controller
//! `tests/session-search.host.spec.ts` over a scripted provider) and the SQLite
//! engine (scenarios of session-query-sqlite `tests/sqlite.spec.ts`, replayed
//! against values recorded from the pinned original by
//! `recorder/record-search.mjs` → `testdata/search.json`).
use super::{
    search::{EventFilter, EventHit, QueryError, SearchPage, SearchRequest, SessionFilter, SessionHit, SessionSearchProvider},
    session_query::{Config, SqliteSearch},
    tests::{header, Store},
    SessionHost,
};
use crate::{
    session_files::{Header, SessionReader},
    sqlite_sessions::LiveSqliteSessions,
    wire::WireText,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

const RECORDED: &str = include_str!("testdata/search.json");

type Script = Box<dyn FnMut(usize, &SearchRequest) -> Result<SearchPage, QueryError> + Send>;

/// A programmable `searchSessions` that records every request.
struct Scripted {
    script: Mutex<Script>,
    calls: Mutex<Vec<SearchRequest>>,
}

impl SessionSearchProvider for Scripted {
    fn search_sessions(&self, request: &SearchRequest) -> Result<SearchPage, QueryError> {
        let count = {
            let mut calls = self.calls.lock().unwrap();
            calls.push(request.clone());
            calls.len()
        };
        (self.script.lock().unwrap())(count, request)
    }
}

fn scripted(script: impl FnMut(usize, &SearchRequest) -> Result<SearchPage, QueryError> + Send + 'static) -> Arc<Scripted> {
    Arc::new(Scripted { script: Mutex::new(Box::new(script)), calls: Mutex::default() })
}

fn hit(id: &str, index: u64) -> SessionHit {
    SessionHit {
        session_id: id.into(),
        live: true,
        persisted: false,
        best_match: EventHit {
            session_id: id.into(),
            seq: index,
            event_type: "user/message".into(),
            time: 200.0 + index as f64,
            surface: "current".into(),
            snippet: format!("match {index}"),
        },
    }
}

fn page(items: Vec<SessionHit>, next: Option<&str>) -> Result<SearchPage, QueryError> {
    Ok(SearchPage { items, next_cursor: next.map(str::to_string) })
}

fn error(code: &'static str, message: &str) -> Result<SearchPage, QueryError> {
    Err(QueryError::new(code, message))
}

fn host_with(ids: &[&str], provider: Option<Arc<Scripted>>) -> SessionHost {
    let mut store = Store::default();
    for id in ids {
        store = store.with(header(id, Some("/project"), 100), Vec::new());
    }
    let mut host = SessionHost::new(Arc::new(store));
    host.search = provider.map(|p| p as Arc<dyn SessionSearchProvider>);
    host
}

fn search(host: &SessionHost, query: &str) -> Value {
    let request = json!({ "query": query }).to_string();
    let result = tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(host.call("session/search", &request));
    match result {
        Ok(ok) => serde_json::from_str(&ok).unwrap(),
        Err(ipc) => json!({ "ok": false, "error": serde_json::from_str::<Value>(&ipc).unwrap() }),
    }
}

fn limits(provider: &Scripted) -> Vec<(Option<f64>, Option<String>)> {
    provider.calls.lock().unwrap().iter().map(|r| (r.limit, r.cursor.clone())).collect()
}

#[test]
fn search_is_unavailable_without_a_query_service() {
    let host = host_with(&["visible"], None);
    let response = search(&host, "query");
    assert_eq!(response["error"]["code"], "gateway/internal");
    assert_eq!(
        response["error"]["message"],
        "session search is unavailable: this deployment does not mount @deepseek-ai/dsh-session-query"
    );
}

#[test]
fn searches_only_list_visible_ids_and_current_conversation_messages() {
    let provider = scripted(|_, _| {
        let mut legacy = hit("legacy", 3);
        legacy.best_match.snippet = "must remain hidden".into();
        let mut cold = hit("cold", 4);
        cold.best_match.event_type = "assistant/message".into();
        cold.best_match.snippet = "the matching answer".into();
        page(vec![legacy, cold], None)
    });
    let store = Store::default()
        .with(header("live", Some("/live"), 100), Vec::new())
        .with(header("cold", Some("/cold"), 100), Vec::new())
        .with(header("legacy", None, 100), Vec::new());
    let mut host = SessionHost::new(Arc::new(store));
    host.search = Some(provider.clone());
    let response = search(&host, "  matching answer  ");
    assert_eq!(response, json!({"ok": true, "value": {"items": [{"sessionId": "cold", "snippet": "the matching answer"}], "hasMore": false}}));
    let calls = provider.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0],
        SearchRequest {
            query: "matching answer".into(),
            session_filters: Vec::new(),
            event_filters: vec![
                EventFilter::Type(vec!["user/message".into(), "assistant/message".into()]),
                EventFilter::Surface(vec!["current".into()]),
            ],
            limit: Some(20.0),
            cursor: None,
            cancel: Default::default(),
            // A provider without a detached handle runs on the host thread
            // and reads its own live writers.
            live: Default::default(),
        }
    );
}

#[test]
fn rejects_invalid_wire_queries_before_invoking_the_provider() {
    let provider = scripted(|_, _| page(Vec::new(), None));
    let host = host_with(&["visible"], Some(provider.clone()));
    for (query, message) in [
        ("", "session search query must not be empty"),
        ("   ", "session search query must not be empty"),
        ("contains\0nul", "session search query must not contain NUL"),
        (&"x".repeat(501), "session search query must contain at most 500 UTF-16 code units"),
    ] {
        let response = search(&host, query);
        assert_eq!(response["error"]["code"], "gateway/bad-request", "{query:?}");
        assert_eq!(response["error"]["message"], message);
    }
    // 500 UTF-16 units after trimming is accepted; an astral character counts two.
    assert_eq!(search(&host, &format!("  {}  ", "x".repeat(500)))["ok"], true);
    assert_eq!(search(&host, &"😀".repeat(251))["error"]["code"], "gateway/bad-request");
    assert_eq!(provider.calls.lock().unwrap().len(), 1);
    // A non-strict request shape is refused by the codec.
    let refused = tokio::runtime::Builder::new_current_thread().build().unwrap()
        .block_on(host.call("session/search", r#"{"query":"x","extra":1}"#)).unwrap_err();
    assert!(refused.contains("gateway/input-invalid"), "{refused}");
}

#[test]
fn returns_an_empty_page_without_the_index_when_nothing_is_visible() {
    let provider = scripted(|_, _| panic!("index must not be called"));
    let mut store = Store::default();
    store = store.with(header("cwdless", None, 1), Vec::new());
    let mut side = header("side", Some("/p"), 1);
    side.origin = Some("side".into());
    store = store.with(side, Vec::new());
    let mut host = SessionHost::new(Arc::new(store));
    host.search = Some(provider);
    assert_eq!(search(&host, "anything"), json!({"ok": true, "value": {"items": [], "hasMore": false}}));
}

#[test]
fn drops_hits_that_violate_the_host_filters() {
    let provider = scripted(|_, _| {
        let with = |index, f: &dyn Fn(&mut EventHit)| {
            let mut item = hit("visible", index);
            f(&mut item.best_match);
            item
        };
        page(
            vec![
                with(0, &|m| m.session_id = "hidden".into()),
                with(1, &|m| m.surface = "shadowed".into()),
                with(2, &|m| m.event_type = "tool/result".into()),
                with(3, &|m| m.snippet = "allowed snippet".into()),
            ],
            None,
        )
    });
    let host = host_with(&["visible"], Some(provider));
    assert_eq!(
        search(&host, "match"),
        json!({"ok": true, "value": {"items": [{"sessionId": "visible", "snippet": "allowed snippet"}], "hasMore": false}})
    );
}

#[test]
fn subagent_children_and_side_conversations_take_no_result_slot() {
    let mut store = Store::default();
    let mut hidden = Vec::new();
    for index in 0..20 {
        let id = format!("hidden-{index}");
        let mut h = header(&id, Some("/p"), 1);
        h.origin = Some(if index % 2 == 0 { "subagent" } else { "side" }.into());
        store = store.with(h, Vec::new());
        hidden.push(hit(&id, index));
    }
    store = store.with(header("visible", Some("/p"), 1), Vec::new());
    let provider = scripted(move |call, _| {
        if call == 1 { page(hidden.clone(), Some("page-2")) } else { page(vec![hit("visible", 20)], None) }
    });
    let mut host = SessionHost::new(Arc::new(store));
    host.search = Some(provider);
    assert_eq!(
        search(&host, "match"),
        json!({"ok": true, "value": {"items": [{"sessionId": "visible", "snippet": "match 20"}], "hasMore": false}})
    );
}

fn visible_ids(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("visible-{i}")).collect()
}

#[test]
fn pages_until_the_twenty_item_boundary_is_known() {
    let ids = visible_ids(22);
    let items: Vec<SessionHit> = ids.iter().enumerate().map(|(i, id)| hit(id, i as u64)).collect();
    let pages = Mutex::new(vec![
        page(items[19..].to_vec(), None),
        page([vec![hit("hidden-ranked-first", 0)], items[..19].to_vec()].concat(), Some("page-2")),
    ]);
    let provider = scripted(move |_, _| pages.lock().unwrap().pop().unwrap());
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let host = host_with(&refs, Some(provider.clone()));
    let response = search(&host, "match");
    assert_eq!(response["value"]["hasMore"], true);
    let got = response["value"]["items"].as_array().unwrap();
    assert_eq!(got.len(), 20);
    assert_eq!(got[19]["sessionId"], "visible-19");
    assert_eq!(limits(&provider), vec![(Some(20.0), None), (Some(20.0), Some("page-2".into()))]);
}

#[test]
fn learns_a_provider_max_limit_and_collects_the_lookahead() {
    let ids = visible_ids(21);
    let items: Vec<SessionHit> = ids.iter().enumerate().map(|(i, id)| hit(id, i as u64)).collect();
    let all = items.clone();
    let provider = scripted(move |_, request| {
        let limit = request.limit.unwrap() as usize;
        if limit > 10 {
            return error("SESSION_QUERY_INVALID_LIMIT", "provider accepts at most 10 items");
        }
        let offset = request.cursor.as_deref().map_or(0, |c| c["offset-".len()..].parse().unwrap());
        let end = all.len().min(offset + limit);
        page(all[offset..end].to_vec(), (end < all.len()).then(|| format!("offset-{end}")).as_deref())
    });
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let host = host_with(&refs, Some(provider.clone()));
    let response = search(&host, "adaptive-page-limit");
    assert_eq!(response["value"]["hasMore"], true);
    let got: Vec<&str> = response["value"]["items"].as_array().unwrap().iter().map(|i| i["sessionId"].as_str().unwrap()).collect();
    assert_eq!(got, refs[..20].to_vec());
    assert_eq!(
        limits(&provider),
        vec![
            (Some(20.0), None),
            (Some(10.0), None),
            (Some(10.0), Some("offset-10".into())),
            (Some(10.0), Some("offset-20".into())),
        ]
    );
    let _ = items;
}

#[test]
fn a_page_limit_probe_counts_inside_the_hundred_call_budget() {
    let provider = scripted(|call, request| {
        if call == 1 {
            assert_eq!(request.limit, Some(20.0));
            return error("SESSION_QUERY_INVALID_LIMIT", "provider accepts at most 10 items");
        }
        assert_eq!(request.limit, Some(10.0));
        page(Vec::new(), Some(&format!("page-{call}")))
    });
    let host = host_with(&["visible"], Some(provider.clone()));
    let response = search(&host, "endless-pages");
    assert_eq!(response["error"]["code"], "gateway/internal");
    assert_eq!(
        response["error"]["message"],
        "session search failed: Error: session search provider exceeded the 100-call work budget"
    );
    assert_eq!(provider.calls.lock().unwrap().len(), 100);
}

#[test]
fn restarts_a_stale_continuation_with_its_learned_limit_and_visibility_snapshot() {
    let provider = scripted(|call, request| match call {
        1 => error("SESSION_QUERY_INVALID_LIMIT", "provider accepts at most 10 items"),
        2 => page(vec![hit("old-only", 0), hit("shared", 1)], Some("old-cursor")),
        3 => {
            assert_eq!(request.cursor.as_deref(), Some("old-cursor"));
            error("SESSION_QUERY_STALE_CURSOR", "provider generation changed")
        }
        4 => {
            assert_eq!(request.cursor, None);
            page(vec![hit("fresh-first", 2), hit("shared", 1)], Some("old-cursor"))
        }
        5 => page(vec![hit("fresh-last", 3), hit("late-visible", 4)], None),
        _ => panic!("unexpected provider call"),
    });
    let host = host_with(&["old-only", "shared", "fresh-first", "fresh-last"], Some(provider.clone()));
    assert_eq!(
        search(&host, "stale-restart"),
        json!({"ok": true, "value": {"items": [
            {"sessionId": "fresh-first", "snippet": "match 2"},
            {"sessionId": "shared", "snippet": "match 1"},
            {"sessionId": "fresh-last", "snippet": "match 3"},
        ], "hasMore": false}})
    );
    assert!(limits(&provider)[1..].iter().all(|(limit, _)| *limit == Some(10.0)));
}

#[test]
fn continuous_stale_restarts_count_against_the_budget() {
    let provider = scripted(|call, request| {
        assert!(call <= 100, "provider was called after the shared budget");
        if request.cursor.is_some() {
            return error("SESSION_QUERY_STALE_CURSOR", "provider generation changed");
        }
        page(vec![hit("partial", 0)], Some(&format!("cursor-{call}")))
    });
    let host = host_with(&["partial"], Some(provider.clone()));
    let response = search(&host, "stale-churn");
    assert!(response["error"]["message"].as_str().unwrap().contains("100-call work budget"));
    assert_eq!(provider.calls.lock().unwrap().len(), 100);
}

#[test]
fn first_page_and_continuation_failures_are_not_adapted() {
    // A stale first page is not retried.
    let provider = scripted(|_, _| error("SESSION_QUERY_STALE_CURSOR", "provider generation changed before paging"));
    let host = host_with(&["visible"], Some(provider.clone()));
    let response = search(&host, "first-page-stale");
    assert_eq!(
        response["error"],
        json!({"code": "gateway/internal", "message": "session search failed: SessionQueryError: provider generation changed before paging", "details": {}})
    );
    assert_eq!(provider.calls.lock().unwrap().len(), 1);
    // An invalid-limit continuation is not adapted.
    let provider = scripted(|call, _| {
        if call == 1 { page(Vec::new(), Some("page-2")) } else { error("SESSION_QUERY_INVALID_LIMIT", "continuation limit is invalid") }
    });
    let host = host_with(&["visible"], Some(provider.clone()));
    assert_eq!(search(&host, "continuation-invalid-limit")["error"]["code"], "gateway/internal");
    assert_eq!(limits(&provider), vec![(Some(20.0), None), (Some(20.0), Some("page-2".into()))]);
    // Adaptation stops at one item.
    let provider = scripted(|_, request| error("SESSION_QUERY_INVALID_LIMIT", &format!("provider rejects {}", request.limit.unwrap())));
    let host = host_with(&["visible"], Some(provider.clone()));
    assert_eq!(search(&host, "minimum-page-limit")["error"]["code"], "gateway/internal");
    let seen: Vec<f64> = limits(&provider).into_iter().map(|(l, _)| l.unwrap()).collect();
    assert_eq!(seen, vec![20.0, 10.0, 5.0, 2.0, 1.0]);
    // An aborted query maps to cancellation.
    let provider = scripted(|_, _| error("SESSION_QUERY_ABORTED", "session-search aborted"));
    let host = host_with(&["visible"], Some(provider));
    assert_eq!(
        search(&host, "aborted")["error"],
        json!({"code": "gateway/cancelled", "message": "session search was aborted", "details": {}})
    );
}

#[test]
fn oversized_pages_are_refused_against_the_learned_limit() {
    let provider = scripted(|_, _| page((0..21).map(|i| hit(&format!("oversized-{i}"), 0)).collect(), None));
    let host = host_with(&["visible"], Some(provider));
    assert_eq!(
        search(&host, "oversized-page")["error"]["message"],
        "session search failed: Error: session search provider returned 21 items; maximum is 20"
    );
    let provider = scripted(|_, request| {
        if request.limit == Some(20.0) {
            return error("SESSION_QUERY_INVALID_LIMIT", "provider accepts at most 10 items");
        }
        page((0..11).map(|i| hit(&format!("oversized-{i}"), 0)).collect(), None)
    });
    let host = host_with(&["visible"], Some(provider.clone()));
    assert!(search(&host, "adapted-oversized-page")["error"]["message"]
        .as_str()
        .unwrap()
        .contains("returned 11 items; maximum is 10"));
    assert_eq!(provider.calls.lock().unwrap().len(), 2);
}

#[test]
fn snippets_are_bounded_to_240_code_points_without_splitting_astral_text() {
    let expected = format!("{}😀", "x".repeat(239));
    let long = format!("{expected}{}", "y".repeat(10_000));
    let provider = scripted(move |_, _| {
        let mut item = hit("visible", 0);
        item.best_match.snippet = long.clone();
        page(vec![item], None)
    });
    let host = host_with(&["visible"], Some(provider));
    assert_eq!(
        search(&host, "bounded-snippet"),
        json!({"ok": true, "value": {"items": [{"sessionId": "visible", "snippet": expected}], "hasMore": false}})
    );
}

#[test]
fn repeated_cursors_fail_closed_and_duplicates_take_no_slot() {
    let provider = scripted(|_, _| page(Vec::new(), Some("repeated")));
    let host = host_with(&["visible"], Some(provider.clone()));
    assert_eq!(
        search(&host, "repeat")["error"]["message"],
        "session search failed: Error: session search provider repeated a continuation cursor"
    );
    assert_eq!(provider.calls.lock().unwrap().len(), 2);
    // The repeated cursor is validated before the authorized lookahead is accepted.
    let ids = visible_ids(21);
    let first: Vec<SessionHit> = ids[..20].iter().enumerate().map(|(i, id)| hit(id, i as u64)).collect();
    let last = hit(&ids[20], 20);
    let provider = scripted(move |call, _| {
        if call == 1 { page(first.clone(), Some("repeated")) } else { page(vec![last.clone()], Some("repeated")) }
    });
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let host = host_with(&refs, Some(provider));
    assert!(search(&host, "repeat-lookahead")["error"]["message"].as_str().unwrap().contains("repeated a continuation cursor"));
    // Duplicate ids count once toward the result and the lookahead.
    let ids = visible_ids(21);
    let mut items: Vec<SessionHit> = ids.iter().enumerate().map(|(i, id)| hit(id, i as u64)).collect();
    items.insert(1, hit(&ids[0], 99));
    let provider = scripted(move |call, _| {
        if call == 1 { page(items[..20].to_vec(), Some("next")) } else { page(items[20..].to_vec(), None) }
    });
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    let host = host_with(&refs, Some(provider));
    let response = search(&host, "duplicates");
    assert_eq!(response["value"]["hasMore"], true);
    assert_eq!(response["value"]["items"][0], json!({"sessionId": "visible-0", "snippet": "match 0"}));
    assert_eq!(response["value"]["items"].as_array().unwrap().len(), 20);
}

// ---- SQLite engine replay ----

fn recorded() -> Value {
    serde_json::from_str(RECORDED).unwrap()
}

fn config(raw: &Value) -> Config {
    let mut map = raw.as_object().cloned().unwrap_or_default();
    map.insert("path".into(), json!(":memory:"));
    Config::resolve(&map).unwrap()
}

fn recorded_header(raw: &Value) -> Header {
    let id = raw["id"].as_str().unwrap();
    let mut h = header(id, raw["cwd"].as_str(), raw["createdAt"].as_u64().unwrap());
    h.parent = raw["parentSession"].as_str().map(WireText::from);
    h
}

fn engine_for(scenario: &Value) -> SqliteSearch {
    let mut store = Store::default();
    for session in scenario["sessions"].as_array().unwrap() {
        store = store.with(recorded_header(&session["header"]), session["events"].as_array().unwrap().clone());
    }
    SqliteSearch::new(config(&scenario["config"]), Arc::new(store), None).unwrap()
}

fn range(filter: &Value) -> (Option<f64>, Option<f64>) {
    (filter["from"].as_f64(), filter["to"].as_f64())
}

fn strings(filter: &Value) -> Vec<String> {
    filter["values"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
}

fn nullable(filter: &Value) -> Vec<Option<String>> {
    filter["values"].as_array().unwrap().iter().map(|v| v.as_str().map(str::to_string)).collect()
}

/// The recorded request in Rust form. The original's sessions were live and
/// unpersisted; the replay's are persisted and not live, so availability swaps.
fn request(raw: &Value) -> SearchRequest {
    let kind = |f: &Value| f["kind"].as_str().map(str::to_string);
    let session_filters = raw["sessionFilters"].as_array().map_or(Vec::new(), |filters| {
        filters
            .iter()
            .map(|f| match kind(f).as_deref() {
                Some("id") => SessionFilter::Id(strings(f)),
                Some("cwd") => SessionFilter::Cwd(nullable(f)),
                Some("created-at") => SessionFilter::CreatedAt { from: range(f).0, to: range(f).1 },
                Some("parent") => SessionFilter::Parent(nullable(f)),
                Some("availability") => SessionFilter::Availability(
                    strings(f)
                        .into_iter()
                        .map(|v| match v.as_str() {
                            "live" => "persisted".into(),
                            "persisted" => "live".into(),
                            _ => v,
                        })
                        .collect(),
                ),
                _ => SessionFilter::Unknown(kind(f)),
            })
            .collect()
    });
    let event_filters = raw["eventFilters"].as_array().map_or(Vec::new(), |filters| {
        filters
            .iter()
            .map(|f| match kind(f).as_deref() {
                Some("seq") => EventFilter::Seq { from: range(f).0, to: range(f).1 },
                Some("time") => EventFilter::Time { from: range(f).0, to: range(f).1 },
                Some("type") => EventFilter::Type(strings(f)),
                Some("surface") => EventFilter::Surface(strings(f)),
                Some("text") => EventFilter::Text(f["text"].as_str().unwrap().into()),
                _ => EventFilter::Unknown(kind(f)),
            })
            .collect()
    });
    SearchRequest {
        query: raw["query"].as_str().unwrap().into(),
        session_filters,
        event_filters,
        limit: raw["limit"].as_f64(),
        cursor: raw["cursor"].as_str().map(str::to_string),
        cancel: Default::default(),
        live: Default::default(),
    }
}

fn outcome(result: Result<SearchPage, QueryError>) -> Value {
    match result {
        Ok(page) => json!({
            "ok": true,
            "items": page.items.iter().map(|item| json!({
                "id": item.session_id,
                "live": item.live,
                "persisted": item.persisted,
                "bestMatch": {
                    "sessionId": item.best_match.session_id,
                    "seq": item.best_match.seq,
                    "type": item.best_match.event_type,
                    "time": item.best_match.time,
                    "surface": item.best_match.surface,
                    "snippet": item.best_match.snippet,
                },
            })).collect::<Vec<_>>(),
            "hasNext": page.next_cursor.is_some(),
        }),
        Err(error) => json!({ "ok": false, "code": error.code, "message": error.message }),
    }
}

fn expected(recorded: &Value) -> Value {
    if recorded["ok"] == true {
        let value = &recorded["value"];
        json!({
            "ok": true,
            "items": value["items"].as_array().unwrap().iter().map(|item| json!({
                "id": item["header"],
                // Swapped like the request: the replay's sessions are persisted, not live.
                "live": item["persisted"],
                "persisted": item["live"],
                "bestMatch": {
                    "sessionId": item["bestMatch"]["sessionId"],
                    "seq": item["bestMatch"]["seq"],
                    "type": item["bestMatch"]["type"],
                    "time": item["bestMatch"]["time"].as_f64(),
                    "surface": item["bestMatch"]["surface"],
                    "snippet": item["bestMatch"]["snippet"],
                },
            })).collect::<Vec<_>>(),
            "hasNext": value["hasNext"],
        })
    } else {
        json!({ "ok": false, "code": recorded["error"]["code"], "message": recorded["error"]["message"] })
    }
}

#[test]
fn the_engine_replays_the_recorded_original_searches() {
    let data = recorded();
    let mut checked = 0;
    for scenario in data["scenarios"].as_array().unwrap() {
        let Some(results) = scenario["results"].as_array() else { continue };
        let engine = engine_for(scenario);
        for case in results {
            let got = outcome(engine.search_sessions(&request(&case["request"])));
            assert_eq!(got, expected(&case["outcome"]), "{} {}", scenario["name"], case["request"]);
            checked += 1;
        }
    }
    assert_eq!(checked, 50);
}

#[test]
fn engine_cursors_continue_bind_to_the_request_and_go_stale_when_the_corpus_changes() {
    let data = recorded();
    let cursor = data["scenarios"].as_array().unwrap().iter().find(|s| s["name"] == "cursor").unwrap();
    let user = |text: &str, time: u64| json!({
        "type": "user/message", "seq": 0, "time": time, "surfaceOp": "append",
        "data": {"content": [{"type": "text", "text": text}], "source": {"kind": "user"}, "role": "user", "id": format!("m-{time}")},
    });
    let store = Arc::new(
        Store::default()
            .with(header("p1", None, 1), vec![user("page token", 10)])
            .with(header("p2", None, 1), vec![user("page token", 20)])
            .with(header("p3", None, 1), vec![user("page token", 30)]),
    );
    let engine = SqliteSearch::new(config(&json!({"defaultLimit": 1, "maxLimit": 5})), store.clone(), None).unwrap();
    let ask = |query: &str, cursor: Option<String>| SearchRequest { query: query.into(), cursor, ..Default::default() };
    let first = engine.search_sessions(&ask("page", None)).unwrap();
    let second = engine.search_sessions(&ask("page", first.next_cursor.clone())).unwrap();
    let pages: Vec<Value> = [&first, &second]
        .iter()
        .map(|p| json!({"ids": p.items.iter().map(|i| i.session_id.clone()).collect::<Vec<_>>(), "hasNext": p.next_cursor.is_some()}))
        .collect();
    assert_eq!(json!(pages), cursor["pages"]);
    let other = engine.search_sessions(&ask("token", first.next_cursor.clone())).unwrap_err();
    assert_eq!((other.code, other.message.as_str()), (cursor["otherRequest"]["code"].as_str().unwrap(), cursor["otherRequest"]["message"].as_str().unwrap()));
    store.sessions.lock().unwrap()[0].1.push(json!({
        "type": "user/message", "seq": 1, "time": 40, "surfaceOp": "append",
        "data": {"content": [{"type": "text", "text": "unrelated"}], "source": {"kind": "user"}, "role": "user", "id": "m-40"},
    }));
    let stale = engine.search_sessions(&ask("page", second.next_cursor.clone())).unwrap_err();
    assert_eq!((stale.code, stale.message.as_str()), (cursor["stale"]["code"].as_str().unwrap(), cursor["stale"]["message"].as_str().unwrap()));
    // Without changes, re-reading the corpus writes nothing and keeps cursors valid.
    let again = engine.search_sessions(&ask("page", None)).unwrap();
    assert!(engine.search_sessions(&ask("page", again.next_cursor)).is_ok());
}

#[test]
fn engine_config_and_never_mode_follow_the_original() {
    let resolve = |raw: Value| Config::resolve(raw.as_object().unwrap()).map(|_| ()).map_err(|e| (e.code, e.message));
    assert_eq!(resolve(json!({"path": ""})), Err(("SESSION_QUERY_INVALID_CONFIG", "session-search SQLite config: path must not be blank".into())));
    assert_eq!(
        resolve(json!({"path": ":memory:", "defaultLimit": 3, "maxLimit": 2})),
        Err(("SESSION_QUERY_INVALID_CONFIG", "session-search SQLite config: defaultLimit must be less than or equal to maxLimit".into()))
    );
    assert_eq!(
        resolve(json!({"path": ":memory:", "journalMode": "memory"})),
        Err(("SESSION_QUERY_INVALID_CONFIG", "session-search SQLite config: journalMode is not supported".into()))
    );
    assert_eq!(
        resolve(json!({"path": ":memory:", "openAt": "later"})),
        Err(("SESSION_QUERY_INVALID_CONFIG", "session-search SQLite config: openAt is not supported".into()))
    );
    assert_eq!(
        resolve(json!({"path": ":memory:", "snippetChars": 0})),
        Err(("SESSION_QUERY_INVALID_CONFIG", "session-search SQLite config: snippetChars must be a positive integer".into()))
    );
    let never = Config::resolve(json!({"path": ":memory:", "openAt": "never"}).as_object().unwrap()).unwrap();
    let engine = SqliteSearch::new(never, Arc::new(Store::default()), None).unwrap();
    let refused = engine.search_sessions(&SearchRequest { query: "x".into(), ..Default::default() }).unwrap_err();
    assert_eq!(refused.code, "SESSION_QUERY_SEARCH_DISABLED");
}

#[test]
fn the_index_file_is_owner_only_and_foreign_databases_are_refused() {
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let root = tempfile::Builder::new().prefix("search-").tempdir_in(&work).unwrap();
    let path = root.path().join("index/search.db");
    let raw = json!({"path": path.to_string_lossy()});
    let engine = SqliteSearch::new(Config::resolve(raw.as_object().unwrap()).unwrap(), Arc::new(Store::default()), None).unwrap();
    drop(engine);
    assert!(path.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
    // Reopening a recognized index works; a foreign database is refused.
    let raw = json!({"path": path.to_string_lossy()});
    assert!(SqliteSearch::new(Config::resolve(raw.as_object().unwrap()).unwrap(), Arc::new(Store::default()), None).is_ok());
    let foreign = root.path().join("foreign.db");
    rusqlite::Connection::open(&foreign).unwrap().execute_batch("CREATE TABLE notes (x)").unwrap();
    let raw = json!({"path": foreign.to_string_lossy()});
    let refused = SqliteSearch::new(Config::resolve(raw.as_object().unwrap()).unwrap(), Arc::new(Store::default()), None)
        .err()
        .unwrap();
    assert_eq!(refused.code, "SESSION_QUERY_INDEX_FAILED");
    assert!(refused.message.contains("is not an empty or recognized derived index"), "{}", refused.message);
}

// ---- Stable corpus (Codex sesshost1 blocker 9) ----

/// The test store with persistence revisions and a hook inside cold reads.
struct Revisioned {
    inner: Arc<Store>,
    revisions: Mutex<HashMap<String, String>>,
    /// Runs once, inside the cold read of the named Session.
    during_read: Mutex<Option<(String, Box<dyn FnOnce() + Send>)>>,
}

impl SessionReader for Revisioned {
    fn workspace_file_session(&self, id: &WireText, d: bool) -> Result<Option<(Header, Option<WireText>)>, String> {
        self.inner.workspace_file_session(id, d)
    }
    fn headers(&self) -> Result<Vec<Header>, String> {
        self.inner.headers()
    }
    fn revisions(&self) -> Result<Vec<(Header, Option<String>)>, String> {
        let revisions = self.revisions.lock().unwrap();
        Ok(self
            .inner
            .headers()?
            .into_iter()
            .map(|h| {
                let revision = revisions.get(&String::from_utf16_lossy(&h.id.0)).cloned();
                (h, revision)
            })
            .collect())
    }
    fn read_history(&self, header: &Header) -> Result<crate::session_history::Snapshot, String> {
        let snapshot = self.inner.read_history(header);
        let mut slot = self.during_read.lock().unwrap();
        if slot.as_ref().is_some_and(|(id, _)| header.id == WireText::from(id.as_str())) {
            let (_, hook) = slot.take().unwrap();
            drop(slot);
            hook();
        }
        snapshot
    }
    fn summarize(&self, headers: Vec<Header>) -> Vec<crate::session_files::Summary> {
        self.inner.summarize(headers)
    }
}

fn said(text: &str, seq: u64, time: u64) -> Value {
    json!({
        "type": "user/message", "seq": seq, "time": time, "surfaceOp": "append",
        "data": {"content": [{"type": "text", "text": text}], "source": {"kind": "user"}, "role": "user", "id": format!("m-{time}")},
    })
}

fn revisioned(sessions: &[(&str, &str)]) -> Arc<Revisioned> {
    let mut store = Store::default();
    let mut revisions = HashMap::new();
    for (index, (id, text)) in sessions.iter().enumerate() {
        store = store.with(header(id, Some("/w"), 1), vec![said(text, 0, 10 + index as u64)]);
        revisions.insert(id.to_string(), format!("head-{id}:1"));
    }
    Arc::new(Revisioned { inner: Arc::new(store), revisions: Mutex::new(revisions), during_read: Mutex::new(None) })
}

fn ids(page: &SearchPage) -> Vec<String> {
    page.items.iter().map(|item| item.session_id.clone()).collect()
}

/// A durable change lands while another stored log is read cold: Session
/// `a` changes after it was read, during the read of `b`. The listings before
/// and after differ, so the corpus is observed again and never indexes the
/// stale `a` beside the current `b`.
#[test]
fn a_durable_change_during_the_cold_reads_is_observed_again() {
    let store = revisioned(&[("a", "alpha"), ("b", "bravo")]);
    let changer = store.clone();
    *store.during_read.lock().unwrap() = Some((
        "b".into(),
        Box::new(move || {
            let mut sessions = changer.inner.sessions.lock().unwrap();
            let entry = sessions.iter_mut().find(|(h, _)| h.id == WireText::from("a")).unwrap();
            entry.1 = vec![said("delta", 0, 30)];
            changer.revisions.lock().unwrap().insert("a".into(), "head-a2:1".into());
        }),
    ));
    let engine = SqliteSearch::new(config(&json!({})), store.clone(), None).unwrap();
    let ask = |query: &str| SearchRequest { query: query.into(), ..Default::default() };
    assert_eq!(ids(&engine.search_sessions(&ask("delta")).unwrap()), ["a"]);
    assert!(ids(&engine.search_sessions(&ask("alpha")).unwrap()).is_empty());
    assert!(store.during_read.lock().unwrap().is_none(), "the hook ran");
}

/// A stored Session replaced by identical logical contents under a new
/// persistence revision is re-indexed: the generation moves and an older
/// continuation goes stale, as the original's `stat` revision makes it.
#[test]
fn a_new_persistence_revision_with_identical_contents_moves_the_generation() {
    let store = revisioned(&[("p1", "page token"), ("p2", "page token"), ("p3", "page token")]);
    let engine = SqliteSearch::new(config(&json!({"defaultLimit": 1, "maxLimit": 5})), store.clone(), None).unwrap();
    let ask = |cursor: Option<String>| SearchRequest { query: "page".into(), cursor, ..Default::default() };
    let first = engine.search_sessions(&ask(None)).unwrap();
    // Unchanged revisions keep the continuation valid.
    let second = engine.search_sessions(&ask(first.next_cursor.clone())).unwrap();
    store.revisions.lock().unwrap().insert("p1".into(), "head-p1-replaced:1".into());
    let stale = engine.search_sessions(&ask(second.next_cursor)).unwrap_err();
    assert_eq!(stale.code, "SESSION_QUERY_STALE_CURSOR");
}

/// A live owner whose header disagrees with its durable one is a source conflict.
#[test]
fn a_live_header_incompatible_with_the_durable_one_is_a_source_conflict() {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let _context = rt.enter();
    let store = revisioned(&[("both", "shared text")]);
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let root = tempfile::Builder::new().prefix("conflict-").tempdir_in(&work).unwrap();
    let files = Arc::new(crate::session_files::SessionStore {
        root: root.path().join("sessions"),
        encoding: crate::session_files::Encoding::Plain,
        cache: None,
    });
    let live = Arc::new(LiveSqliteSessions::new(files));
    let mut moved = header("both", Some("/elsewhere"), 1);
    moved.cwd = Some(WireText(crate::workspaces::path_units(&dunce::canonicalize(root.path()).unwrap()).unwrap()));
    let _writer = live.create(&moved, None).unwrap().unwrap();
    let engine = SqliteSearch::new(config(&json!({})), store, Some(live)).unwrap();
    let error = engine
        .search_sessions(&SearchRequest { query: "shared".into(), ..Default::default() })
        .unwrap_err();
    assert_eq!(
        (error.code, error.message.as_str()),
        ("SESSION_QUERY_SOURCE_CONFLICT", "session source headers conflict for session \"both\"")
    );
}

/// Codex sesshost1 should-fix: reversing the values inside one filter keeps
/// a continuation valid (`canonicalFilters` sorts each filter's values).
#[test]
fn reordered_filter_values_continue_the_same_cursor() {
    let store = revisioned(&[("p1", "page token"), ("p2", "page token"), ("p3", "page token")]);
    let engine = SqliteSearch::new(config(&json!({"defaultLimit": 1, "maxLimit": 5})), store, None).unwrap();
    let ask = |types: &[&str], cursor: Option<String>| SearchRequest {
        query: "page".into(),
        event_filters: vec![EventFilter::Type(types.iter().map(|t| t.to_string()).collect())],
        session_filters: vec![SessionFilter::Id(vec!["p3".into(), "p1".into(), "p2".into()])],
        cursor,
        ..Default::default()
    };
    let first = engine.search_sessions(&ask(&["user/message", "assistant/message"], None)).unwrap();
    let mut reversed = ask(&["assistant/message", "user/message"], first.next_cursor.clone());
    reversed.session_filters = vec![SessionFilter::Id(vec!["p1".into(), "p2".into(), "p3".into()])];
    let second = engine.search_sessions(&reversed).unwrap();
    assert_eq!(second.items.len(), 1);
}

/// Codex sesshost1 should-fix: the caller's cancellation reaches the
/// engine. Aborting inside the first cold read stops reconciliation before
/// any other log is read and before anything is committed, and the Host
/// reports `gateway/cancelled`.
#[test]
fn a_cancelled_search_stops_reconciliation_and_reports_cancelled() {
    use super::search::Cancel;
    let store = revisioned(&[("c1", "cancel me"), ("c2", "cancel me"), ("c3", "cancel me")]);
    let cancel = Cancel::new();
    let trip = cancel.clone();
    *store.during_read.lock().unwrap() = Some(("c1".into(), Box::new(move || trip.cancel())));
    let engine = Arc::new(SqliteSearch::new(config(&json!({})), store.clone(), None).unwrap());
    let request = SearchRequest { query: "cancel".into(), cancel: cancel.clone(), ..Default::default() };
    let error = engine.search_sessions(&request).unwrap_err();
    assert_eq!((error.code, error.message.as_str()), ("SESSION_QUERY_ABORTED", "session-search aborted"));
    assert_eq!(*store.inner.reads.lock().unwrap(), 1, "no further log was read");
    // Nothing was committed: a later search reads every log again.
    let page = engine.search_sessions(&SearchRequest { query: "cancel".into(), ..Default::default() }).unwrap();
    assert_eq!(page.items.len(), 3);
    assert_eq!(*store.inner.reads.lock().unwrap(), 4);

    let mut host = SessionHost::new(store.inner.clone());
    host.search = Some(engine);
    let cancel = host.cancellations.begin("r1");
    host.cancellations.cancel("r1");
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let response = rt.block_on(host.call_with("session/search", r#"{"query":"cancel"}"#, cancel)).unwrap_err();
    let response: Value = serde_json::from_str(&response).unwrap();
    assert_eq!((response["code"].clone(), response["message"].clone()), (json!("gateway/cancelled"), json!("session search was aborted")));
    host.cancellations.end("r1");
}

/// Codex sesshost1 should-fix: `persisted` is persistence membership. A
/// SQLite create the original `list` already reports (pending, not yet
/// flushed) is persisted while live, so a persisted-only filter keeps it; a
/// live Session the persistence listing does not report is live only.
#[test]
fn persisted_follows_persistence_membership_including_pending_creates() {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let _context = rt.enter();
    use crate::session_files::{Encoding, SessionStore};
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let root = tempfile::Builder::new().prefix("pending-").tempdir_in(&work).unwrap();
    let files = SessionStore { root: root.path().join("sessions"), encoding: Encoding::Plain, cache: None };
    let sqlite = Arc::new(crate::sqlite_sessions::SqliteSessions::new(files, &json!({})).unwrap());
    let live = Arc::new(LiveSqliteSessions::new(sqlite.clone()));
    let mut pending = header("pending", Some("/w"), 1);
    pending.cwd = Some(WireText(crate::workspaces::path_units(&dunce::canonicalize(root.path()).unwrap()).unwrap()));
    let writer = live.create(&pending, None).unwrap().unwrap();
    writer
        .append(vec![crate::sqlite_sessions::SessionEventInput {
            event_type: WireText::from("user/message"),
            data: serde_json::value::to_raw_value(
                &json!({"content": [{"type": "text", "text": "pending words"}], "source": {"kind": "user"}, "role": "user", "id": "m1"}),
            )
            .unwrap(),
            source_event_seqs: None,
            surface_op: Some(crate::sqlite_sessions::SessionSurfaceOperation::Append),
        }])
        .unwrap();
    let listed = sqlite.revisions().unwrap();
    assert_eq!(listed.len(), 1, "the pending create is listed");
    assert!(listed[0].1.as_deref().unwrap().starts_with("pending:"));
    let engine = SqliteSearch::new(config(&json!({})), sqlite.clone(), Some(live.clone())).unwrap();
    let ask = |availability: Option<&str>| SearchRequest {
        query: "pending".into(),
        session_filters: availability.map(|a| vec![SessionFilter::Availability(vec![a.into()])]).unwrap_or_default(),
        ..Default::default()
    };
    let page = engine.search_sessions(&ask(None)).unwrap();
    assert_eq!(page.items.iter().map(|hit| (hit.live, hit.persisted)).collect::<Vec<_>>(), [(true, true)]);
    assert_eq!(ids(&engine.search_sessions(&ask(Some("persisted"))).unwrap()), ["pending"]);

    // A live owner over a backend whose listing omits it is live only.
    let unlisted = revisioned(&[]);
    let engine = SqliteSearch::new(config(&json!({})), unlisted, Some(live)).unwrap();
    let page = engine.search_sessions(&ask(None)).unwrap();
    assert_eq!(page.items.iter().map(|hit| (hit.live, hit.persisted)).collect::<Vec<_>>(), [(true, false)]);
    assert!(engine.search_sessions(&ask(Some("persisted"))).unwrap().items.is_empty());
}
