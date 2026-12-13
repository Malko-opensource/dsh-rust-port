F='desktop_sessions::tests::the_session_controller'
MUTANTS=[
 ('m6-no-live-first','desktop_sessions.rs','        if let Some(found) = self.live_agent(id) {\n            return found;\n        }\n        let wire','        let wire',F),
]
