//! Filesystem-independent execution of a patch over one tool call's services.
mod commit;
mod contract;
mod plan;
mod preflight;

pub use crate::error_classes::port_types_abcc7d84842f::FsErrorCode as FsCode;
use crate::error_classes::{port_types_abcc7d84842f::FsError, NativeCause, NativeError};
use crate::fs_patch::PatchHunk;
use crate::wire::{MaybeMissing, NonEmpty, WireNumber, WireText};
pub use contract::{
    Change, DeleteOutcome, EditOutcome, Failure, FailureCode, Info, Outcome, PathInfo, Record,
    Refusal, Report, Target, Version, WriteIntent, WriteOutcome,
};

use std::sync::Arc;

#[derive(Debug)]
pub struct FsIssue {
    pub code: FsCode,
    pub error: NativeError,
}
impl FsIssue {
    pub fn new(code: FsCode, message: WireText) -> Self {
        Self {
            code,
            error: FsError(&message, &code.as_str().into(), None),
        }
    }
}

pub fn remediate(issue: FsIssue, path: &WireText) -> FsIssue {
    let message = match issue.code {
        FsCode::V_FS_NOT_OBSERVED => contract::read_first(path),
        FsCode::V_FS_STALE_VERSION => contract::read_again(&issue.error.message),
        _ => return issue,
    };
    let code = issue.code;
    FsIssue {
        code,
        error: FsError(
            &message,
            &code.as_str().into(),
            Some(NativeCause::from_error(issue.error)),
        ),
    }
}

#[derive(Debug)]
pub enum HostError<E> {
    Filesystem(FsIssue),
    Other(E),
}
impl<E> From<FsIssue> for HostError<E> {
    fn from(error: FsIssue) -> Self {
        Self::Filesystem(error)
    }
}
pub type Call<T, E> = Result<T, HostError<E>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceIntent {
    Edit,
    Delete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatSignal {
    Tool,
    Independent,
}

/// Bind an implementation to one execution's actor, cancellation signal and
/// resolved sandbox policy. Resolution options are sampled anew for each path.
#[allow(async_fn_in_trait)]
pub trait ReadHost {
    type Error;
    fn observation_binding(&self) -> Option<crate::fs_observation::Binding<'_>> {
        None
    }
    async fn session_cwd(&self) -> Call<Option<WireText>, Self::Error>;
    async fn resolve(&self, path: &WireText, cwd: Option<&WireText>) -> Call<Target, Self::Error>;
    async fn lstat(
        &self,
        raw_path: &WireText,
        cwd: Option<&WireText>,
    ) -> Call<Option<PathInfo>, Self::Error>;
    async fn stat(&self, target: &Target, signal: StatSignal) -> Call<Option<Info>, Self::Error>;
    async fn read_text(&self, target: &Target) -> Call<WireText, Self::Error>;
    async fn source_intent(
        &self,
        target: &Target,
        intent: SourceIntent,
    ) -> Call<Option<Version>, Self::Error> {
        match self.observation_binding() {
            Some(binding) => binding
                .source_intent(target, intent)
                .await
                .map_err(Into::into),
            None => Ok(None),
        }
    }
    async fn destination_intent(&self, target: &Target) -> Call<Option<WriteIntent>, Self::Error> {
        match self.observation_binding() {
            Some(binding) => binding.write_intent(target).await.map_err(Into::into),
            None => Ok(None),
        }
    }
    fn map_error(&self, issue: FsIssue) -> Result<FsIssue, Self::Error>;
}

pub struct Moved {
    pub destination: WriteOutcome,
    pub source: Result<Option<WireText>, FsIssue>,
}
#[allow(async_fn_in_trait)]
pub trait PatchHost: ReadHost {
    fn aborted(&self) -> bool;
    async fn write(
        &self,
        target: &Target,
        content: &WireText,
        intent: Option<WriteIntent>,
    ) -> Call<WriteOutcome, Self::Error>;
    async fn edit(
        &self,
        target: &Target,
        hunks: &[PatchHunk],
        version: Option<Version>,
    ) -> Call<EditOutcome, Self::Error>;
    async fn delete(
        &self,
        target: &Target,
        version: Option<Version>,
    ) -> Call<DeleteOutcome, Self::Error>;
    async fn move_file(
        &self,
        source: &Target,
        destination: &Target,
        hunks: &[PatchHunk],
        source_version: Option<Version>,
        destination_intent: Option<WriteIntent>,
    ) -> Call<Moved, Self::Error>;
    fn observed(&self, target: &Target, present: Option<Version>) -> Call<(), Self::Error> {
        if let Some(binding) = self.observation_binding() {
            use crate::fs_observation::Observation;
            let observation =
                present.map_or_else(Observation::from_absent, Observation::from_present);
            binding.observed(target, &observation);
        }
        Ok(())
    }
    fn process_path(&self, target: &Target) -> Call<WireText, Self::Error>;
}

impl Failure {
    fn new(code: &'static str, message: WireText) -> Self {
        Self {
            f_code: FailureCode::from_wire_value(code)
                .expect("code belongs to the patch failure domain"),
            f_message: message,
            f_hunkLine: MaybeMissing::Missing,
        }
    }
}
fn mapped<H: ReadHost>(host: &H, issue: FsIssue, path: &WireText) -> Result<Failure, H::Error> {
    let issue = remediate(host.map_error(issue)?, path);
    Ok(Failure::new(issue.code.as_str(), issue.error.message))
}

pub enum Effect {
    Add(WireText),
    Delete,
    Update(Vec<PatchHunk>),
    Move {
        destination: Arc<Target>,
        hunks: Vec<PatchHunk>,
    },
}
pub struct Operation {
    pub record: Record,
    pub target: Arc<Target>,
    pub raw_path: WireText,
    pub effect: Effect,
}
pub enum Admission {
    Syntax(Failure),
    Refused(NonEmpty<Refusal>),
    Ready(Vec<Operation>),
}
pub async fn prepare_patch<H: ReadHost>(host: &H, patch: &WireText) -> Result<Admission, H::Error> {
    let parsed = match crate::fs_patch::parse_patch(&patch.0) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Ok(Admission::Syntax(Failure::new(
                "PATCH_SYNTAX",
                error.message(),
            )))
        }
    };
    let (operations, mut refusals) = plan::resolve_plan(host, parsed).await?;
    let mut state = preflight::Preflight::new();
    let mut ready = Vec::new();
    for op in operations {
        match state.check(host, &op).await? {
            Some(failure) => refusals.push(Refusal {
                f_operation: op.record,
                f_failure: failure,
            }),
            None => ready.push(op),
        }
    }
    if refusals.is_empty() {
        return Ok(Admission::Ready(ready));
    }
    refusals.sort_by(|a, b| {
        a.f_operation
            .f_index
            .get()
            .total_cmp(&b.f_operation.f_index.get())
    });
    Ok(Admission::Refused(
        NonEmpty::from_vec(refusals).expect("at least one refusal"),
    ))
}

pub async fn execute_patch<H: PatchHost>(host: &H, patch: &WireText) -> Result<Report, H::Error> {
    match prepare_patch(host, patch).await? {
        Admission::Syntax(failure) => Ok(Report::from_syntax(failure)),
        Admission::Refused(refusals) => Ok(Report::from_preflight(refusals)),
        Admission::Ready(ops) => commit::commit(host, ops).await,
    }
}
