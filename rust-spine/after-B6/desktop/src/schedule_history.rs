//! Packaged owner transport for native Schedule Remote methods.
use crate::{backend, native_documents};
use ported_runtime::{
    schedule_activity::{
        CatalogError, HistoryError, RunError, RunReply, ScheduleActivity, UpdateError, UpdateReply,
    },
    wire_records::port_types_dc26c652f488::{
        T_ScheduleCreateRequest, T_ScheduleDeliveryHistoryRequest, T_ScheduleEditRequest,
        T_ScheduleListRequest, T_ScheduleRunRequest, T_ScheduleViewRequest,
    },
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use tauri::Webview;

const ENDPOINT: &str = "schedule/history";

fn failure(code: &str, message: &str, details: Value) -> String {
    json!({ "code": code, "message": message, "details": details }).to_string()
}

fn input<T: DeserializeOwned>(endpoint: &str, request: &str) -> Result<T, String> {
    serde_json::from_str(request).map_err(|error| {
        failure(
            "gateway/input-invalid",
            &error.to_string(),
            json!({"endpoint":endpoint,"field":"request"}),
        )
    })
}

fn schedule<'a>(
    host: &'a backend::HostUse,
    endpoint: &str,
) -> Result<&'a ScheduleActivity, String> {
    host.schedule_activity
        .as_ref()
        .map_err(|error| failure("gateway/internal", error, json!({})))?
        .as_deref()
        .ok_or_else(|| {
            failure(
                "gateway/service-unavailable",
                "Active Schedule service is unavailable",
                json!({"endpoint":endpoint}),
            )
        })
}

fn reply<T: Serialize>(value: T) -> Result<String, String> {
    #[derive(Serialize)]
    struct Reply<T> {
        ok: bool,
        value: T,
    }
    serde_json::to_string(&Reply { ok: true, value }).map_err(|error| error.to_string())
}

fn changed(host: &backend::HostUse) {
    if let Err(error) = host.streams.emit("schedule/changed", &[]) {
        eprintln!("Schedule change notification failed: {error}");
    }
    if let Some(driver) = &*host.schedule_driver {
        driver.request();
    }
}

fn mutation_error(error: UpdateError) -> String {
    match error {
        UpdateError::Input(error) => failure(
            "schedule/input-invalid",
            &error.message,
            json!({"code":error.code}),
        ),
        UpdateError::Storage(message) => failure("gateway/internal", &message, json!({})),
    }
}

fn run_error(error: RunError) -> String {
    match error {
        RunError::Storage(message) => failure("gateway/internal", &message, json!({})),
        RunError::TargetUnavailable(message) => failure(
            "gateway/service-unavailable",
            message,
            json!({"endpoint":"schedule/run"}),
        ),
        RunError::Archived(id) => {
            let id = String::from_utf16_lossy(&id.0);
            failure(
                "schedule/target-archived",
                &format!("Session {id} is archived"),
                json!({"sessionId": id}),
            )
        }
    }
}

#[tauri::command]
pub(crate) async fn schedule_delivery_history(
    webview: Webview,
    request: String,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    let request: T_ScheduleDeliveryHistoryRequest = input(ENDPOINT, &request)?;
    let host = backend::access(&webview)?;
    // Schedule state and its targets (agents, sessions) are Host state.
    host.spawn(move |host| async move {
        let activity = schedule(&host, ENDPOINT)?;
        let value = activity
            .history(request)
            .await
            .map_err(|error| match error {
                HistoryError::InvalidLimit => failure(
                    "schedule/input-invalid",
                    "Delivery history limit must be a safe integer from 1 through 100.",
                    json!({"code":"invalid_rule"}),
                ),
                HistoryError::Storage(error) => failure("gateway/internal", &error, json!({})),
            })?;
        reply(value)
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}

#[tauri::command]
pub(crate) async fn schedule_request(
    webview: Webview,
    endpoint: String,
    request: String,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    let host = backend::access(&webview)?;
    // Schedule state and its targets (agents, sessions) are Host state.
    host.spawn(move |host| async move {
        let activity = schedule(&host, &endpoint)?;
        let map_error = |error| match error {
            CatalogError::InvalidBounds => failure(
                "schedule/input-invalid",
                "limit must be 1-500 and offset must be a non-negative integer.",
                json!({"code":"invalid_rule"}),
            ),
            CatalogError::Storage(message) => failure("gateway/internal", &message, json!({})),
        };
        let storage_error = |message: String| failure("gateway/internal", &message, json!({}));
        match endpoint.as_str() {
            // No parameters, no side effects; the effective limit from the Host's Schedule configuration.
            "schedule/deliveryLimits" => reply(activity.delivery_limits()),
            "schedule/catalog" => reply(activity.catalog().await.map_err(map_error)?),
            "schedule/list" => {
                let request: T_ScheduleListRequest = input(&endpoint, &request)?;
                reply(activity.list(request).await.map_err(map_error)?)
            }
            "schedule/view" => {
                let request: T_ScheduleViewRequest = input(&endpoint, &request)?;
                reply(activity.view(request).await.map_err(map_error)?)
            }
            "schedule/create" => {
                let request: T_ScheduleCreateRequest = input(&endpoint, &request)?;
                let entry = activity
                    .create(request, host.schedule_targets())
                    .await
                    .map_err(mutation_error)?;
                changed(&host);
                reply(entry)
            }
            "schedule/run" => {
                let request: T_ScheduleRunRequest = input(&endpoint, &request)?;
                // Host admission is retained until the accepted publication and
                // receipt finish, even if the calling WebView stops awaiting the
                // reply: the host task runs to completion.
                let result = activity
                    .run(request, host.schedule_targets())
                    .await
                    .map_err(run_error)?;
                if matches!(&result, RunReply::Entry(_)) {
                    changed(&host);
                }
                reply(result)
            }
            "schedule/edit" => match input(&endpoint, &request)? {
                T_ScheduleEditRequest::V0(request) => {
                    let result = activity
                        .update(request, host.schedule_targets())
                        .await
                        .map_err(mutation_error)?;
                    if matches!(&result, UpdateReply::Entry(_)) {
                        changed(&host);
                    }
                    reply(result)
                }
                T_ScheduleEditRequest::V1(request) => {
                    let result = activity.delete(request).await.map_err(storage_error)?;
                    if result["deleted"] == true {
                        changed(&host);
                    }
                    reply(result)
                }
            },
            "schedule/deleteInactive" => {
                let deleted = activity.delete_inactive().await;
                if !matches!(deleted, Ok(0)) {
                    changed(&host);
                }
                reply(json!({ "deleted": deleted.map_err(storage_error)? }))
            }
            _ => Err(failure(
                "gateway/input-invalid",
                "Unknown native Schedule request",
                json!({ "endpoint": endpoint }),
            )),
        }
    })
    .await
    .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))?
}
