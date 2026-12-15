use super::*;
use crate::fs_patch::{apply_hunks, ApplyHunksResult};
use std::collections::HashMap;

struct State {
    exists: bool,
    info: Option<Info>,
    content: Option<WireText>,
    touched: bool,
}
pub(super) struct Preflight {
    states: HashMap<WireText, State>,
}

impl Preflight {
    pub(super) fn new() -> Self {
        Self {
            states: HashMap::new(),
        }
    }

    async fn state<H: ReadHost>(
        &mut self,
        host: &H,
        target: &Target,
    ) -> Call<&mut State, H::Error> {
        use std::collections::hash_map::Entry;
        Ok(
            match self.states.entry(target.f_targetKey.value().clone()) {
                Entry::Occupied(e) => e.into_mut(),
                Entry::Vacant(e) => {
                    let info = host.stat(target, StatSignal::Tool).await?;
                    e.insert(State {
                        exists: info.is_some(),
                        info,
                        content: None,
                        touched: false,
                    })
                }
            },
        )
    }

    fn publish(&mut self, target: &Target, content: Option<WireText>) {
        self.states.insert(
            target.f_targetKey.value().clone(),
            State {
                exists: content.is_some(),
                info: None,
                content,
                touched: true,
            },
        );
    }

    pub(super) async fn check<H: ReadHost>(
        &mut self,
        host: &H,
        op: &Operation,
    ) -> Result<Option<Failure>, H::Error> {
        let mut path = &op.target.f_displayPath;
        match self.simulate(host, op, &mut path).await {
            Ok(result) => Ok(result),
            Err(HostError::Filesystem(e)) => mapped(host, e, path).map(Some),
            Err(HostError::Other(e)) => Err(e),
        }
    }

    async fn simulate<'op, H: ReadHost>(
        &mut self,
        host: &H,
        op: &'op Operation,
        path: &mut &'op WireText,
    ) -> Call<Option<Failure>, H::Error> {
        let target = &*op.target;
        if let Effect::Move { destination, .. } = &op.effect {
            if destination.f_targetKey == target.f_targetKey {
                return Err(FsIssue::new(
                    FsCode::V_FS_SAME_TARGET,
                    contract::same_target(&target.f_displayPath),
                )
                .into());
            }
        }
        if matches!(op.effect, Effect::Delete | Effect::Move { .. }) {
            let cwd = host.session_cwd().await?;
            let info = host.lstat(&op.raw_path, cwd.as_ref()).await?;
            if info.is_some_and(|v| v.f_type.wire_value() == "symlink") {
                let verb = if matches!(op.effect, Effect::Delete) {
                    "delete"
                } else {
                    "move"
                };
                return Ok(Some(Failure::new(
                    "PATCH_SYMLINK_SOURCE",
                    contract::link_source(&verb.into(), &target.f_displayPath),
                )));
            }
        }
        let state = self.state(host, target).await?;
        match &op.effect {
            Effect::Add(text) => {
                destination(host, state, target).await?;
                self.publish(target, Some(text.clone()));
            }
            Effect::Delete => {
                source(host, state, target, "delete").await?;
                self.publish(target, None);
            }
            Effect::Update(hunks) | Effect::Move { hunks, .. } => {
                let moving = matches!(op.effect, Effect::Move { .. });
                source(host, state, target, if moving { "move" } else { "edit" }).await?;
                if let Effect::Move {
                    destination: dest, ..
                } = &op.effect
                {
                    *path = &dest.f_displayPath;
                    destination(host, self.state(host, dest).await?, dest).await?;
                    *path = &target.f_displayPath;
                }
                let source = self
                    .states
                    .get_mut(target.f_targetKey.value())
                    .expect("source state was sampled");
                if source.content.is_none() {
                    let text = host.read_text(target).await?;
                    if text.0.contains(&0) {
                        return Err(FsIssue::new(
                            FsCode::V_FS_NOT_TEXT,
                            contract::binary(&target.f_displayPath),
                        )
                        .into());
                    }
                    source.content = Some(normalize_lf(&text.0));
                }
                let text = &source
                    .content
                    .as_ref()
                    .expect("source content was sampled")
                    .0;
                match apply_hunks(text, hunks) {
                    ApplyHunksResult::V0(done) => {
                        if let Effect::Move { destination, .. } = &op.effect {
                            self.publish(destination, Some(done.f_after));
                            self.publish(target, None);
                        } else {
                            self.publish(target, Some(done.f_after));
                        }
                    }
                    ApplyHunksResult::V1(error) => {
                        let f = error.f_failure;
                        let stage = f.f_stage.wire_value();
                        let preview = preview(
                            f.f_pattern
                                .first()
                                .map(|t| t.0.as_slice())
                                .unwrap_or_default(),
                        );
                        let number = f.f_hunkLineNumber;
                        let line = WireText::from(number.get().to_string().as_str());
                        let message = contract::mismatch(
                            &target.f_displayPath,
                            &line,
                            &stage.into(),
                            &preview,
                        );
                        return Ok(Some(Failure {
                            f_code: FailureCode::from_wire_value(
                                FsCode::V_FS_PATCH_MISMATCH.as_str(),
                            )
                            .unwrap(),
                            f_message: message,
                            f_hunkLine: MaybeMissing::Present(number),
                        }));
                    }
                }
            }
        }
        Ok(None)
    }
}

fn regular(state: &State, target: &Target) -> Result<(), FsIssue> {
    if state
        .info
        .as_ref()
        .is_some_and(|x| x.f_type.wire_value() != "file")
    {
        Err(FsIssue::new(
            FsCode::V_FS_NOT_REGULAR_FILE,
            contract::not_regular(&target.f_displayPath),
        ))
    } else {
        Ok(())
    }
}

async fn source<H: ReadHost>(
    host: &H,
    state: &State,
    target: &Target,
    verb: &str,
) -> Call<(), H::Error> {
    let kind = if verb == "delete" {
        SourceIntent::Delete
    } else {
        SourceIntent::Edit
    };
    let version = if state.touched {
        None
    } else {
        host.source_intent(target, kind).await?
    };
    let path = &target.f_displayPath;
    if !state.exists {
        return Err(FsIssue::new(
            FsCode::V_FS_NOT_FOUND,
            contract::not_found(&verb.into(), path),
        )
        .into());
    }
    regular(state, target)?;
    if version
        .as_ref()
        .is_some_and(|v| Some(v) != state.info.as_ref().map(|info| &info.f_version))
    {
        return Err(FsIssue::new(
            FsCode::V_FS_STALE_VERSION,
            contract::source_stale(&verb.into(), path),
        )
        .into());
    }
    Ok(())
}

async fn destination<H: ReadHost>(host: &H, state: &State, target: &Target) -> Call<(), H::Error> {
    let intent = if state.touched {
        None
    } else {
        host.destination_intent(target).await?
    };
    regular(state, target)?;
    match intent.as_ref().map(crate::fs_observation::write_guard) {
        Some(None) if state.exists => Err(FsIssue::new(
            FsCode::V_FS_NOT_OBSERVED,
            contract::destination_unread(&target.f_displayPath),
        )
        .into()),
        Some(Some(version))
            if !state.exists || state.info.as_ref().map(|i| &i.f_version) != Some(version) =>
        {
            Err(FsIssue::new(
                FsCode::V_FS_STALE_VERSION,
                contract::destination_stale(&target.f_displayPath),
            )
            .into())
        }
        _ => Ok(()),
    }
}

fn normalize_lf(text: &[u16]) -> WireText {
    let mut out = Vec::with_capacity(text.len());
    for (i, &unit) in text.iter().enumerate() {
        if unit != 13 || text.get(i + 1) != Some(&10) {
            out.push(unit);
        }
    }
    WireText(out)
}

// Array.from(string) counts scalar pairs together and leaves isolated halves intact.
fn preview(text: &[u16]) -> WireText {
    let mut i = 0;
    for _ in 0..contract::PREVIEW_LIMIT {
        if i == text.len() {
            break;
        }
        let high = (0xd800..=0xdbff).contains(&text[i]);
        i += 1;
        if high && text.get(i).is_some_and(|u| (0xdc00..=0xdfff).contains(u)) {
            i += 1;
        }
    }
    let mut units = text[..i].to_vec();
    if i < text.len() {
        units.push(0x2026);
    }
    WireText(units)
}
