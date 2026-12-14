use super::*;
use crate::{
    attachment_store::{CompressionError, CompressionLimiter},
    error_classes::NativeCause,
};
use serde_json::json;
use std::{future::Future, pin::Pin, sync::mpsc, task::Poll};
fn reference() -> AttachmentRef {
    serde_json::from_value(json!({"attachmentId":format!("sha256:{}","a".repeat(64)),"mediaType":"image/png","bytes":8,"width":2,"height":3})).unwrap()
}
fn target() -> Target {
    serde_json::from_value(
        json!({"width":3,"height":4,"maxImageBytes":2000,"imageTargetBytes":1000}),
    )
    .unwrap()
}
async fn pending<T>(mut f: Pin<&mut impl Future<Output = T>>) {
    std::future::poll_fn(|cx| {
        assert!(f.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
}
#[tokio::test(flavor = "current_thread")]
async fn listeners_share_results_and_only_the_last_cancellation_aborts_the_worker() {
    let dir = tempfile::tempdir().unwrap();
    let store = LocalAttachments::with_request_settings(
        dir.path().join("objects-root"),
        dir.path().join("cache"),
        raster::Settings::default(),
        1,
        ResizePolicy::default(),
    )
    .unwrap();
    let (release, gate) = mpsc::channel::<()>();
    store.images.enqueue([Box::new(
        move |_: &raster::Settings, _slot: super::super::compression::Slot| {
            let _ = gate.recv();
        },
    ) as Job]);
    let a = AbortSignal::default();
    let b = AbortSignal::default();
    let mut first = Box::pin(store.read_image_request(reference(), target(), Some(&a)));
    let mut second = Box::pin(store.read_image_request(reference(), target(), Some(&b)));
    pending(first.as_mut()).await;
    pending(second.as_mut()).await;
    let current = || {
        store
            .requests
            .active
            .lock()
            .unwrap()
            .values()
            .next()
            .unwrap()
            .clone()
    };
    let old = current();
    assert_eq!(old.listeners.lock().unwrap().count, 2);
    a.abort("disconnected".into());
    assert!(old.signal.reason().is_none());
    assert_eq!(old.listeners.lock().unwrap().count, 1);
    let first_error = first.await.err().unwrap();
    let StoreFailure::Aborted(reason) = first_error.as_ref() else {
        panic!("expected cancellation");
    };
    let wrapped = reason.value.downcast_ref::<RequestCancelled>().unwrap();
    assert!(Arc::ptr_eq(
        &wrapped.cause.value,
        &a.reason().unwrap().value
    ));
    b.abort_error(io::Error::other("last listener"));
    assert!(Arc::ptr_eq(
        &old.signal.reason().unwrap().value,
        &b.reason().unwrap().value
    ));
    assert!(second.await.is_err());
    let mut retry = Box::pin(store.read_image_request(reference(), target(), None));
    let mut sibling = Box::pin(store.read_image_request(reference(), target(), None));
    pending(retry.as_mut()).await;
    pending(sibling.as_mut()).await;
    assert!(!Arc::ptr_eq(&old, &current()));
    release.send(()).unwrap();
    let e = retry.await.err().unwrap();
    let other = sibling.await.err().unwrap();
    assert!(Arc::ptr_eq(&e, &other));
    assert!(
        matches!(e.as_ref(),StoreFailure::Attachment(e) if e.field("code").is_some_and(|s|String::from_utf16_lossy(&s.0)=="ATTACHMENT_NOT_FOUND"))
    );
}
#[tokio::test(flavor = "current_thread")]
async fn compression_releases_in_fifo_order_and_preserves_native_rejections() {
    let limiter = Arc::new(CompressionLimiter::new(1));
    let order = Arc::new(Mutex::new(Vec::new()));
    let (send, wait) = tokio::sync::oneshot::channel();
    let first = limiter.run({
        let order = order.clone();
        move || async move {
            order.lock().unwrap().push(1);
            wait.await.unwrap();
            Ok(())
        }
    });
    let reason = NativeCause::new("bad native return".to_string());
    let second = limiter.run({
        let order = order.clone();
        let reason = reason.clone();
        move || async move {
            order.lock().unwrap().push(2);
            Err::<(), _>(StoreFailure::Rejected(reason))
        }
    });
    let third = limiter.run({
        let order = order.clone();
        move || async move {
            order.lock().unwrap().push(3);
            Ok(())
        }
    });
    send.send(()).unwrap();
    first.await.unwrap();
    let error = second.await.unwrap_err();
    third.await.unwrap();
    let StoreFailure::Rejected(cause) = error else {
        panic!("missing rejection");
    };
    assert!(cause
        .downcast_ref::<CompressionError>()
        .unwrap()
        .cause
        .identical(&reason));
    let typed = NativeCause::from_error(io::Error::other("typed"));
    assert!(crate::attachment_store::compression_failure(typed.clone()).identical(&typed));
    assert_eq!(*order.lock().unwrap(), vec![1, 2, 3]);
}
