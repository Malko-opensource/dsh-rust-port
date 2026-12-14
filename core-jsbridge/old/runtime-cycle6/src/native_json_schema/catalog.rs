// Generated Zod JSON validators for pinned original declarations.
use super::Schema;
#[doc = "packages/api/settings-controller/src/index.ts#settingsNamespaceRequestSchema"]
const S_04783690C8AEF4F89A: &Schema = &Schema::Object(&[("ns", Schema::Text(1), false)]);
#[doc = "packages/client/connection/src/rpc-schema.ts#rpcIdSchema"]
const S_F5CB68D759933F8AE5: &Schema = &Schema::Text(0);
#[doc = "packages/core/system-prompt/src/projection.ts#stateSchema"]
const S_E99F34EC16BB28E57A: &Schema = &Schema::Object(&[("sections", Schema::Array(&Schema::Object(&[("name", Schema::Text(0), false), ("order", Schema::Number, false), ("text", Schema::Text(0), false)])), false), ("complete", Schema::Bool, false), ("needsRebuild", Schema::Bool, false)]);
#[doc = "packages/experimental/speech-to-text-deepseek/src/request.ts#recognized"]
const S_D00A0237FEA3932DFC: &Schema = &Schema::Object(&[("text", Schema::Text(0), false), ("duration_ms", Schema::Number, true)]);
#[doc = "packages/experimental/speech-to-text-deepseek/src/request.ts#failure"]
const S_8AFBCA345B19299622: &Schema = &Schema::Object(&[("error", Schema::Object(&[("message", Schema::Text(0), false)]), false)]);
#[doc = "packages/experimental/text-to-speech-deepseek/src/request.ts#failure"]
const S_7CCE6B6777FCE73885: &Schema = &Schema::Object(&[("error", Schema::Object(&[("message", Schema::Text(0), false)]), false)]);
#[doc = "packages/llm/token-meter/src/breakdown-projection.ts#tokenCount"]
const S_0AE8D8E858EA623EBE: &Schema = &Schema::NonnegativeInteger;
#[doc = "packages/llm/token-meter/src/breakdown-projection.ts#breakdownSchema"]
const S_653B4766671E4B1DB6: &Schema = &Schema::StrictObject(&[("systemTokens", Schema::NonnegativeInteger, false), ("toolsTokens", Schema::NonnegativeInteger, false), ("messageTokens", Schema::NonnegativeInteger, false)]);
#[doc = "packages/llm/token-meter/src/measurement-projection.ts#countSchema"]
const S_8A791A6A58D004B0E0: &Schema = &Schema::Number;
#[doc = "packages/llm/token-meter/src/usage-projection.ts#projectionSchema"]
const S_1CBABFDA2EB41CC16B: &Schema = &Schema::StrictObject(&[("uncachedInputTokens", Schema::NonnegativeInteger, false), ("outputTokens", Schema::NonnegativeInteger, false), ("cacheReadTokens", Schema::NonnegativeInteger, false), ("cacheWriteTokens", Schema::NonnegativeInteger, false)]);
#[doc = "packages/llm/token-meter/src/usage-projection.ts#tokenUsageStateSchema"]
const S_EE40C834FD3C0A345E: &Schema = &Schema::StrictObject(&[("totals", Schema::StrictObject(&[("uncachedInputTokens", Schema::NonnegativeInteger, false), ("outputTokens", Schema::NonnegativeInteger, false), ("cacheReadTokens", Schema::NonnegativeInteger, false), ("cacheWriteTokens", Schema::NonnegativeInteger, false)]), false), ("last", Schema::Nullable(&Schema::Object(&[("turn", Schema::NonnegativeInteger, false), ("step", Schema::NonnegativeInteger, false), ("buckets", Schema::StrictObject(&[("uncachedInputTokens", Schema::NonnegativeInteger, false), ("outputTokens", Schema::NonnegativeInteger, false), ("cacheReadTokens", Schema::NonnegativeInteger, false), ("cacheWriteTokens", Schema::NonnegativeInteger, false)]), false)])), false)]);
#[doc = "packages/preset/agent-preset-registry/src/session.ts#agentPresetSchema"]
const S_D844883615EAF1EEF7: &Schema = &Schema::Union(&[Schema::Text(0), Schema::Null]);
#[doc = "packages/session-query/session-query/src/list-metadata.ts#sessionListMetadataSchema"]
const S_95A16E2C97288A42A6: &Schema = &Schema::Object(&[("blank", Schema::Bool, false), ("lastPromptAt", Schema::Nullable(&Schema::Number), false)]);
#[doc = "packages/session/session-persistence-sqlite/src/vacuum.ts#requestSchema"]
const S_75C5C038FEC85BBB39: &Schema = &Schema::Object(&[("path", Schema::Text(0), false), ("appId", Schema::SafeInteger, false), ("version", Schema::SafeInteger, false), ("vacuum", Schema::Text(0), false), ("checkpoint", Schema::Text(0), false)]);
#[doc = "packages/session/session-persistence-sqlite/src/vacuum.ts#appIdRow"]
const S_8B4BB9E06F1E03B6E1: &Schema = &Schema::Object(&[("application_id", Schema::SafeInteger, false)]);
#[doc = "packages/session/session-persistence-sqlite/src/vacuum.ts#versionRow"]
const S_F988CD628D933A268C: &Schema = &Schema::Object(&[("user_version", Schema::SafeInteger, false)]);
#[doc = "packages/session/session-persistence-sqlite/src/vacuum.ts#checkpointRow"]
const S_482CDA9AA7D79456D8: &Schema = &Schema::Object(&[("busy", Schema::SafeInteger, false)]);
#[doc = "packages/session/session-title/src/index.ts#titleViewSchema"]
const S_C09C94106555F81C64: &Schema = &Schema::Nullable(&Schema::Text(1));
pub(super) const RECOGNIZED: &Schema = S_D00A0237FEA3932DFC;
pub(super) const RECOGNITION_FAILURE: &Schema = S_8AFBCA345B19299622;
pub(super) fn recognition_code(status: u16) -> &'static str {
    match status {
        400 => "invalid-audio",
        402 => "quota-exceeded",
        404 => "service-unavailable",
        408 => "timeout",
        413 => "invalid-audio",
        429 => "rate-limited",
        503 => "rate-limited",
        504 => "timeout",
        _ => "service-error",
    }
}
pub(super) const RECOGNITION_MESSAGE_LIMIT: usize = 200;
pub(super) const SYNTHESIS_FAILURE: &Schema = S_7CCE6B6777FCE73885;
pub(super) const SYNTHESIS_MESSAGE_LIMIT: usize = 200;
pub(super) const SYNTHESIS_ERROR_LIMIT: usize = 16384;
pub fn lookup(path: &str, binding: &str) -> Option<&'static Schema> {
    match (path, binding) {
        ("packages/api/settings-controller/src/index.ts", "settingsNamespaceRequestSchema") => Some(S_04783690C8AEF4F89A),
        ("packages/client/connection/src/rpc-schema.ts", "rpcIdSchema") => Some(S_F5CB68D759933F8AE5),
        ("packages/core/system-prompt/src/projection.ts", "stateSchema") => Some(S_E99F34EC16BB28E57A),
        ("packages/experimental/speech-to-text-deepseek/src/request.ts", "recognized") => Some(S_D00A0237FEA3932DFC),
        ("packages/experimental/speech-to-text-deepseek/src/request.ts", "failure") => Some(S_8AFBCA345B19299622),
        ("packages/experimental/text-to-speech-deepseek/src/request.ts", "failure") => Some(S_7CCE6B6777FCE73885),
        ("packages/llm/token-meter/src/breakdown-projection.ts", "tokenCount") => Some(S_0AE8D8E858EA623EBE),
        ("packages/llm/token-meter/src/breakdown-projection.ts", "breakdownSchema") => Some(S_653B4766671E4B1DB6),
        ("packages/llm/token-meter/src/measurement-projection.ts", "countSchema") => Some(S_8A791A6A58D004B0E0),
        ("packages/llm/token-meter/src/usage-projection.ts", "projectionSchema") => Some(S_1CBABFDA2EB41CC16B),
        ("packages/llm/token-meter/src/usage-projection.ts", "tokenUsageStateSchema") => Some(S_EE40C834FD3C0A345E),
        ("packages/preset/agent-preset-registry/src/session.ts", "agentPresetSchema") => Some(S_D844883615EAF1EEF7),
        ("packages/session-query/session-query/src/list-metadata.ts", "sessionListMetadataSchema") => Some(S_95A16E2C97288A42A6),
        ("packages/session/session-persistence-sqlite/src/vacuum.ts", "requestSchema") => Some(S_75C5C038FEC85BBB39),
        ("packages/session/session-persistence-sqlite/src/vacuum.ts", "appIdRow") => Some(S_8B4BB9E06F1E03B6E1),
        ("packages/session/session-persistence-sqlite/src/vacuum.ts", "versionRow") => Some(S_F988CD628D933A268C),
        ("packages/session/session-persistence-sqlite/src/vacuum.ts", "checkpointRow") => Some(S_482CDA9AA7D79456D8),
        ("packages/session/session-title/src/index.ts", "titleViewSchema") => Some(S_C09C94106555F81C64),
        _ => None,
    }
}
