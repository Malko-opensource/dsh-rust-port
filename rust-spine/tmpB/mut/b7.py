F='desktop_sessions desktop_sessions::tests::the_session_controller plugin_host::registries::tools leaves2::tool_session_control'
MUTANTS=[
 ('m1-tool-no-card','plugins/leaves2/tool_session_control.rs','        Some(present_call(args))\n','        let _ = args; None\n',F),
 ('m2-ignore-scope','plugin_host/registries/tools.rs','self.handler(name, agent).flatten()?.present_call(args)','self.handler(name, None).flatten()?.present_call(args)',F),
 ('m3-live-no-owner-check','desktop_sessions.rs','Some(if agent.header()["origin"] == "subagent" {','Some(if false {',F),
 ('m4-stored-no-owner-check','desktop_sessions.rs','        if header.origin.as_deref() == Some("subagent") {\n            return Err(ControllerError::subagent_owned(id));\n        }\n','',F),
 ('m5-notfound-internal','desktop_sessions.rs','            Ok(_) => return Err(ControllerError::not_found(id)),','            Ok(_) => return Err(ControllerError::new(INTERNAL, "x")),',F),
 ('m6-no-live-first','desktop_sessions.rs','        if let Some(found) = self.live_agent(id) {\n            return found;\n        }\n        let wire','        let wire',F),
]
