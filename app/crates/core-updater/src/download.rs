//! Chunked asset download with a progress callback (§3.5.3, TLS-only —
//! reqwest is built with rustls and rejects non-HTTPS here).

use std::path::Path;

use futures_util::StreamExt;

use crate::error::UpdateError;

/// Stream `url` into `dest`, calling `on_progress(bytes_done, total_or_0)`
/// per chunk. A partial file is removed before the error propagates so a
/// half-written download can never reach the verify step.
pub async fn download_asset(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<(), UpdateError> {
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let resp = client
        .get(url)
        .header(
            reqwest::header::USER_AGENT,
            "win11-taskbar-redesign-updater",
        )
        .send()
        .await?;
    let status = resp.status();
    if !status.is_success() {
        return Err(UpdateError::Status(status.as_u16()));
    }
    let total = resp.content_length().unwrap_or(0);

    let tmp = dest.with_extension("part");
    let mut file = tokio::fs::File::create(&tmp).await?;
    let mut written = 0u64;
    let mut stream = resp.bytes_stream();
    let result: Result<(), UpdateError> = async {
        use tokio::io::AsyncWriteExt;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            written += chunk.len() as u64;
            on_progress(written, total);
        }
        file.flush().await?;
        Ok(())
    }
    .await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&tmp).await;
        return result;
    }
    tokio::fs::rename(&tmp, dest).await?;
    Ok(())
}
