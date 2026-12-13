use super::contract::RecordKind;
use super::*;
use crate::fs_patch::PatchOperation;
use crate::wire::MaybeMissing;
use std::collections::HashMap;

async fn resolve<H: ReadHost>(
    host: &H,
    cache: &mut HashMap<WireText, Arc<Target>>,
    raw: &WireText,
) -> Call<Arc<Target>, H::Error> {
    let cwd = host.session_cwd().await?;
    let target = host.resolve(raw, cwd.as_ref()).await?;
    Ok(cache
        .entry(target.f_targetKey.value().clone())
        .or_insert_with(|| Arc::new(target))
        .clone())
}

pub(super) async fn resolve_plan<H: ReadHost>(
    host: &H,
    parsed: Vec<PatchOperation>,
) -> Result<(Vec<Operation>, Vec<Refusal>), H::Error> {
    let mut cache = HashMap::new();
    let mut operations = Vec::new();
    let mut refusals = Vec::new();
    for (i, op) in parsed.into_iter().enumerate() {
        let (raw, line, kind, destination) = match &op {
            PatchOperation::V0(v) => (&v.f_path, v.f_lineNumber, "add", None),
            PatchOperation::V1(v) => (&v.f_path, v.f_lineNumber, "delete", None),
            PatchOperation::V2(v) => match &v.f_moveTo {
                MaybeMissing::Missing => (&v.f_path, v.f_lineNumber, "update", None),
                MaybeMissing::Present(dest) => (&v.f_path, v.f_lineNumber, "move", Some(dest)),
            },
        };
        let raw = raw.clone();
        let mut record = Record {
            f_index: WireNumber::from_finite(i as f64).unwrap(),
            f_kind: RecordKind::from_wire_value(kind).expect("known operation kind"),
            f_patchLine: line,
            f_path: raw.clone(),
            f_destination: destination
                .cloned()
                .map_or(MaybeMissing::Missing, MaybeMissing::Present),
        };
        let target = match resolve(host, &mut cache, &raw).await {
            Ok(target) => target,
            Err(HostError::Other(e)) => return Err(e),
            Err(HostError::Filesystem(e)) => {
                refusals.push(Refusal {
                    f_operation: record,
                    f_failure: mapped(host, e, &raw)?,
                });
                continue;
            }
        };
        record.f_path = target.f_displayPath.clone();
        let effect = match op {
            PatchOperation::V0(v) => Effect::Add(v.f_content),
            PatchOperation::V1(_) => Effect::Delete,
            PatchOperation::V2(v) => match v.f_moveTo {
                MaybeMissing::Missing => Effect::Update(v.f_hunks),
                MaybeMissing::Present(dest) => match resolve(host, &mut cache, &dest).await {
                    Err(HostError::Other(e)) => return Err(e),
                    Err(HostError::Filesystem(e)) => {
                        refusals.push(Refusal {
                            f_operation: record,
                            f_failure: mapped(host, e, &dest)?,
                        });
                        continue;
                    }
                    Ok(destination) => {
                        record.f_destination =
                            MaybeMissing::Present(destination.f_displayPath.clone());
                        Effect::Move {
                            destination,
                            hunks: v.f_hunks,
                        }
                    }
                },
            },
        };
        operations.push(Operation {
            record,
            target,
            raw_path: raw,
            effect,
        });
    }
    Ok((operations, refusals))
}
