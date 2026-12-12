from make import patch
CAP='ported_runtime::experimental::inspector::capture'
patch('desktop/src/file_actions.rs',[
('''    let mut response = loop {
        let response = pinned_client(&url)
            .await?
            .get(url.clone())
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !REDIRECTS.contains(&response.status().as_u16()) {
            break response;
        }''','''    let (mut response, mut observed) = loop {
        let client = pinned_client(&url).await?;
        let request = client.get(url.clone()).build().map_err(|e| e.to_string())?;
        let observed = capture::observe_built(&request);
        let sent = client.execute(request).await;
        let observed = capture::after_send(observed, &sent);
        let response = sent.map_err(|e| e.to_string())?;
        if !REDIRECTS.contains(&response.status().as_u16()) {
            break (response, observed);
        }
        // Each manual-redirect hop is its own observed request, as each fetch was.
        if let Some(observed) = observed {
            observed.finish(None);
        }'''),
('''        if bytes.len() + chunk.len() > limit {
            return Err("Original image exceeds the download limit".to_string());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((media_type, bytes))''','''        if bytes.len() + chunk.len() > limit {
            return Err("Original image exceeds the download limit".to_string());
        }
        if let Some(observed) = observed.as_mut() {
            observed.response_body(&chunk);
        }
        bytes.extend_from_slice(&chunk);
    }
    if let Some(observed) = observed.take() {
        observed.finish(None);
    }
    Ok((media_type, bytes))'''),
('''use crate::document_owner::Document;
''','''use crate::document_owner::Document;
use ported_runtime::experimental::inspector::capture;
'''),
('''        for _ in 0..=20 {
            let response = client
                .get(url.clone())
                .send()
                .await
                .map_err(|_| "File download interrupted".to_string())?;
            if !REDIRECTS.contains(&response.status().as_u16()) {
                return Ok(response);
            }''','''        for _ in 0..=20 {
            let request = client
                .get(url.clone())
                .build()
                .map_err(|_| "File download interrupted".to_string())?;
            let observed = capture::observe_built(&request);
            let sent = client.execute(request).await;
            let observed = capture::after_send(observed, &sent);
            let response = sent.map_err(|_| "File download interrupted".to_string())?;
            if !REDIRECTS.contains(&response.status().as_u16()) {
                return Ok((response, observed));
            }
            if let Some(observed) = observed {
                observed.finish(None);
            }'''),
('''    let mut response = tokio::time::timeout(started, start)
        .await
        .map_err(|_| "File download timed out".to_string())??;''','''    let (mut response, mut observed) = tokio::time::timeout(started, start)
        .await
        .map_err(|_| "File download timed out".to_string())??;'''),
('''        .map_err(|_| "File download interrupted".to_string())?
    {
        target.write(chunk.to_vec()).await?;
    }
    Ok(Outcome::Saved)''','''        .map_err(|_| "File download interrupted".to_string())?
    {
        if let Some(observed) = observed.as_mut() {
            observed.response_body(&chunk);
        }
        target.write(chunk.to_vec()).await?;
    }
    if let Some(observed) = observed.take() {
        observed.finish(None);
    }
    Ok(Outcome::Saved)'''),
],'02-desktop-file-actions.patch')

patch('desktop/src/mandatory_policy.rs',[
('''    let response = request
        .header("x-client-arch", identity.arch)
        .header("x-client-update-channel", channel)
        .header("x-client-bundled-dsh-version", identity.bundled_version)
        .send()
        .await
        .map_err(|_| PolicyError::Unavailable)?;''','''    let request = request
        .header("x-client-arch", identity.arch)
        .header("x-client-update-channel", channel)
        .header("x-client-bundled-dsh-version", identity.bundled_version)
        .build()
        .map_err(|_| PolicyError::Unavailable)?;
    let observed = capture::observe_built(&request);
    let sent = client.execute(request).await;
    let observed = capture::after_send(observed, &sent);
    let response = sent.map_err(|_| PolicyError::Unavailable)?;'''),
('''    let bytes = response
        .bytes()
        .await
        .map_err(|_| PolicyError::Unavailable)?;
    let body = serde_json::from_slice''','''    let bytes = response
        .bytes()
        .await
        .map_err(|_| PolicyError::Unavailable)?;
    if let Some(mut observed) = observed {
        observed.response_body(&bytes);
        observed.finish(None);
    }
    let body = serde_json::from_slice'''),
('''use reqwest::{Client, Url};
''','''use ported_runtime::experimental::inspector::capture;
use reqwest::{Client, Url};
'''),
],'03-desktop-mandatory-policy.patch')

patch('desktop/src/update_download.rs',[
('''        let mut response = client
            .get(self.url.clone())
            .send()
            .await
            .map_err(network_error)?;''','''        let request = client.get(self.url.clone()).build().map_err(network_error)?;
        let observed = capture::observe_built(&request);
        let sent = client.execute(request).await;
        let mut observed = capture::after_send(observed, &sent);
        let mut response = sent.map_err(network_error)?;'''),
('''            copied += chunk.len() as u64;
            if copied > MAX_BYTES''','''            if let Some(observed) = observed.as_mut() {
                observed.response_body(&chunk);
            }
            copied += chunk.len() as u64;
            if copied > MAX_BYTES'''),
('''        if copied == 0 || total.is_some_and(|size| size != copied) {''','''        if let Some(observed) = observed.take() {
            observed.finish(None);
        }
        if copied == 0 || total.is_some_and(|size| size != copied) {'''),
('''use reqwest::{Client, Url};
''','''use ported_runtime::experimental::inspector::capture;
use reqwest::{Client, Url};
'''),
],'04-desktop-update-download.patch')
