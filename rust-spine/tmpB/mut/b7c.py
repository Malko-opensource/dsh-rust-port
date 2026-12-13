MUTANTS=[
 ('m7-resume-in-waiter','desktop_sessions.rs','        let resolution = crate::plugin_host::Invocation::spawn(async move { sessions.resolve_agent(&id, default()).await });\n        Box::pin(async move {\n            resolution.await.unwrap_or_else(|error| Err(ControllerError::new(INTERNAL, format!("{failed}: Error: {error}"))))\n        })','        let _ = (&failed, INTERNAL, ControllerError::not_found);\n        Box::pin(async move { sessions.resolve_agent(&id, default()).await })','desktop_sessions::tests::the_session_controller'),
]
