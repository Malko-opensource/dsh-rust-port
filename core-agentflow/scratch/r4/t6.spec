<<<<
    #[tokio::test]
    #[ignore = "host bug: session_history.rs publish() applies an image/offload twice (projected_messages.extend(updates), then project_image_offload again), so every offload append fails with 'already offloaded'"]
    async fn image_offload_request_error_retries() {
====
    #[tokio::test]
    async fn image_offload_request_error_retries() {
>>>>
<<<<
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await, ("Error: exit_plan_mode is only available in plan mode".into(), true));
====
        assert_eq!(h.call(&agent, "exit_plan_mode", plan.clone()).await, ("Error: exit_plan_mode is only available in plan mode".into(), true));
        // The thrown error's identity is recorded with the result (pipeline.ts:768).
        let result = h.events(&agent).into_iter().rev().find(|event| event["type"] == "tool/result").unwrap();
        assert_eq!(result["data"]["error"], json!({"name": "PlanModeError", "code": "PLAN_NOT_ACTIVE"}));
>>>>
