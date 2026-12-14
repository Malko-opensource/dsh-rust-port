#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_VIEWER_GLOBAL_ROLE() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("liveshare:viewer-global")),
("resource", D::Text("global")),
("actions", D::Array(&[D::Text("commands/list"),
D::Text("llm/listConfigurableProviders"),
D::Text("llm/listProviders"),
D::Text("session/canOpenWorkspacePath"),
D::Text("session/control"),
D::Text("session/list"),
D::Text("session/modelCatalog"),
D::Text("pluginEvents/follow"),
D::Text("productAnalytics/enabled"),
D::Text("productAnalytics/report"),
D::Text("productAnalytics/watchPolicy"),
D::Text("speech/cancelPreparation"),
D::Text("speech/catalog"),
D::Text("speech/follow"),
D::Text("speech/prepare"),
D::Text("speech/transcribe"),
D::Text("workspace/follow")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VIEWER_SESSION_READ_ROLE() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("liveshare:viewer-session-read")),
("resource", D::Text("session")),
("actions", D::Array(&[D::Text("commands/list"),
D::Text("fileReferences/list"),
D::Text("fileUploads/upload"),
D::Text("goals/get"),
D::Text("goals/edit"),
D::Text("goals/clear"),
D::Text("goals/complete"),
D::Text("goals/create"),
D::Text("goals/pause"),
D::Text("goals/resume"),
D::Text("job/list"),
D::Text("job/follow"),
D::Text("session/attachment"),
D::Text("session/control"),
D::Text("session/events"),
D::Text("session/follow"),
D::Text("session/list"),
D::Text("session/observeEvent"),
D::Text("session/observeProjections"),
D::Text("session/observeState"),
D::Text("session/page"),
D::Text("session/projections"),
D::Text("session/state"),
D::Text("sessionReferenceResolver/candidates"),
D::Text("userQuestions/answer"),
D::Text("userQuestions/attachWait"),
D::Text("session/wait"),
D::Text("skills/list"),
D::Text("toolResults/watch"),
D::Text("workspace/follow"),
D::Text("event:api-session/activity"),
D::Text("event:api-session/added"),
D::Text("event:api-session/error"),
D::Text("event:api-session/removed"),
D::Text("event:api-session/status")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VIEWER_FORK_ROLE() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("liveshare:viewer-fork")),
("resource", D::Text("session")),
("actions", D::Array(&[D::Text("session/fork")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VIEWER_SOURCE_WRITE_ROLE() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("liveshare:viewer-source-write")),
("resource", D::Text("session")),
("actions", D::Array(&[D::Text("session/prompt"),
D::Text("session/cancel")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VIEWER_CHILD_ROLE() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("liveshare:viewer-child")),
("resource", D::Text("session")),
("actions", D::Array(&[D::Text("session/prompt"),
D::Text("session/cancel"),
D::Text("session/rename")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_VIEWER_WORKSPACE_ROLE() -> Value {
    const LITERAL: D = D::Object(&[("name", D::Text("liveshare:viewer-workspace")),
("resource", D::Text("workspace")),
("actions", D::Array(&[D::Text("workspace/follow")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
