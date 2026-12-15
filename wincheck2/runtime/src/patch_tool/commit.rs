use super::*;
use indexmap::IndexSet;
use std::{
    future::{poll_fn, Future},
    pin::pin,
    task::Poll,
};

type Before<'a> = Vec<(&'a Target, Option<Version>)>;

/// Promise.all starts both move-target samples before waiting for either one.
async fn pair<A, E>(
    first: impl Future<Output = Result<A, E>>,
    second: impl Future<Output = Result<A, E>>,
) -> Result<(A, A), E> {
    let mut a = pin!(first);
    let mut b = pin!(second);
    let mut left = None;
    let mut right = None;
    poll_fn(|cx| {
        if left.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                left = Some(v);
            }
        }
        if right.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                right = Some(v);
            }
        }
        if left.as_ref().is_some_and(Result::is_err) {
            if let Some(Err(e)) = left.take() {
                return Poll::Ready(Err(e));
            }
        }
        if right.as_ref().is_some_and(Result::is_err) {
            if let Some(Err(e)) = right.take() {
                return Poll::Ready(Err(e));
            }
        }
        if left.is_some() && right.is_some() {
            if let (Some(Ok(x)), Some(Ok(y))) = (left.take(), right.take()) {
                return Poll::Ready(Ok((x, y)));
            }
        }
        Poll::Pending
    })
    .await
}

async fn sample<'a, H: ReadHost>(host: &H, op: &'a Operation) -> Call<Before<'a>, H::Error> {
    let src = &*op.target;
    if let Effect::Move { destination, .. } = &op.effect {
        let dest = &**destination;
        let (a, b) = pair(
            host.stat(dest, StatSignal::Tool),
            host.stat(src, StatSignal::Tool),
        )
        .await?;
        Ok(vec![
            (dest, a.map(|i| i.f_version)),
            (src, b.map(|i| i.f_version)),
        ])
    } else {
        Ok(vec![(
            src,
            host.stat(src, StatSignal::Tool).await?.map(|i| i.f_version),
        )])
    }
}

async fn unchanged<H: ReadHost>(host: &H, before: &Before<'_>) -> Result<bool, H::Error> {
    for (target, version) in before {
        match host.stat(target, StatSignal::Independent).await {
            Ok(info) if info.as_ref().map(|i| &i.f_version) == version.as_ref() => {}
            Ok(_) | Err(HostError::Filesystem(_)) => return Ok(false),
            Err(HostError::Other(e)) => return Err(e),
        }
    }
    Ok(true)
}

enum Published {
    Done(Vec<Change>),
    Failed(Failure, Vec<Change>),
    Unknown(Failure),
}

async fn mutate<'a, H: PatchHost>(
    host: &H,
    op: &'a Operation,
    started: &mut bool,
    path: &mut &'a WireText,
) -> Call<Published, H::Error> {
    let target = &*op.target;
    let change = match &op.effect {
        Effect::Add(content) => {
            let intent = host.destination_intent(target).await?;
            *started = true;
            let written = host.write(target, content, intent).await?;
            host.observed(target, Some(written.f_version))?;
            Change {
                f_path: host.process_path(target)?,
                f_before: written.f_before,
                f_after: Some(written.f_after),
            }
        }
        Effect::Update(hunks) => {
            let version = host.source_intent(target, SourceIntent::Edit).await?;
            *started = true;
            let edit = host.edit(target, hunks, version).await?;
            host.observed(target, Some(edit.f_version))?;
            Change {
                f_path: host.process_path(target)?,
                f_before: Some(edit.f_before),
                f_after: Some(edit.f_after),
            }
        }
        Effect::Delete => {
            let version = host.source_intent(target, SourceIntent::Delete).await?;
            *started = true;
            let deleted = host.delete(target, version).await?;
            host.observed(target, None)?;
            Change {
                f_path: host.process_path(target)?,
                f_before: deleted.f_before,
                f_after: None,
            }
        }
        Effect::Move { destination, hunks } => {
            let version = host.source_intent(target, SourceIntent::Edit).await?;
            *path = &destination.f_displayPath;
            let intent = host.destination_intent(destination).await?;
            *started = true;
            let moved = host
                .move_file(target, destination, hunks, version, intent)
                .await?;
            let written = moved.destination;
            let mut changes = vec![Change {
                f_path: host.process_path(destination)?,
                f_before: written.f_before,
                f_after: Some(written.f_after),
            }];
            host.observed(destination, Some(written.f_version))?;
            return match moved.source {
                Ok(before) => {
                    host.observed(target, None)?;
                    changes.push(Change {
                        f_path: host.process_path(target)?,
                        f_before: before,
                        f_after: None,
                    });
                    Ok(Published::Done(changes))
                }
                Err(issue) => Ok(Published::Failed(
                    mapped(host, issue, &target.f_displayPath).map_err(HostError::Other)?,
                    changes,
                )),
            };
        }
    };
    Ok(Published::Done(vec![change]))
}

async fn attempt<H: PatchHost>(host: &H, op: &Operation) -> Result<Published, H::Error> {
    let mut started = false;
    let mut path = &op.target.f_displayPath;
    let mut before = Vec::new();
    let result = match sample(host, op).await {
        Ok(entries) => {
            before = entries;
            mutate(host, op, &mut started, &mut path).await
        }
        Err(e) => Err(e),
    };
    match result {
        Ok(done) => Ok(done),
        Err(HostError::Other(e)) => Err(e),
        Err(HostError::Filesystem(e)) => {
            let code = e.code;
            let mut failure = mapped(host, e, path)?;
            if started
                && (code == FsCode::V_FS_ABORTED
                    || (code == FsCode::V_FS_IO_ERROR && !unchanged(host, &before).await?))
            {
                failure.f_message = contract::uncertain(&failure.f_message);
                Ok(Published::Unknown(failure))
            } else {
                Ok(Published::Failed(failure, Vec::new()))
            }
        }
    }
}

pub(super) async fn commit<H: PatchHost>(
    host: &H,
    ops: Vec<Operation>,
) -> Result<Report, H::Error> {
    let mut outcomes = Vec::with_capacity(ops.len());
    let mut paths = IndexSet::new();
    let mut cancelled = false;
    let mut iter = ops.into_iter();
    while let Some(op) = iter.next() {
        if host.aborted() {
            cancelled = true;
            outcomes.push(Outcome::from_skipped(op.record));
            break;
        }
        let result = attempt(host, &op).await?;
        if let Published::Done(changes) | Published::Failed(_, changes) = &result {
            paths.extend(changes.iter().map(|c| c.f_path.clone()));
        }
        let stop = !matches!(result, Published::Done(_));
        let operation = op.record;
        outcomes.push(match result {
            Published::Done(changes) => Outcome::from_completed(operation, changes),
            Published::Failed(failure, changes) => {
                Outcome::from_failed(operation, failure, changes)
            }
            Published::Unknown(failure) => Outcome::from_unknown(operation, failure),
        });
        if stop {
            cancelled = host.aborted();
            break;
        }
    }
    outcomes.extend(iter.map(|op| Outcome::from_skipped(op.record)));
    Ok(Report::from_commit(
        outcomes,
        paths.into_iter().collect(),
        cancelled,
    ))
}
