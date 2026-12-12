from make import patch
patch('desktop/src/update_feed.rs',[
('''    let mut response = request.send().await.map_err(transport_error)?;''','''    let request = request.build().map_err(transport_error)?;
    let observed = ported_runtime::experimental::inspector::capture::observe_built(&request);
    let sent = client.execute(request).await;
    let mut observed = ported_runtime::experimental::inspector::capture::after_send(observed, &sent);
    let mut response = sent.map_err(transport_error)?;'''),
('''        if bytes.len().saturating_add(part.len()) > MAX_METADATA {
            return Err("Desktop metadata exceeds size limit".into());
        }
        bytes.extend_from_slice(&part);
    }''','''        if bytes.len().saturating_add(part.len()) > MAX_METADATA {
            return Err("Desktop metadata exceeds size limit".into());
        }
        if let Some(observed) = observed.as_mut() {
            observed.response_body(&part);
        }
        bytes.extend_from_slice(&part);
    }
    if let Some(observed) = observed.take() {
        observed.finish(None);
    }'''),
],'05-desktop-update-feed.patch')
