//! Downloading an asset: streamed to a `.part` file, never more bytes than the manifest says, SHA-256 checked before
//! the file gets its name.

use std::path::{Path, PathBuf};

use lb_formats::engine_manifest::EngineAsset;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::channel::ReleaseChannel;
use crate::error::{UpdateError, UpdateProblem};

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Downloads `asset` into `folder`; `progress(done, total)` is called as bytes arrive, and `stop` ends the download when
/// it completes. Returns the checked file.
pub async fn download(
    channel: &ReleaseChannel,
    asset: &EngineAsset,
    folder: &Path,
    mut progress: impl FnMut(u64, Option<u64>),
    stop: impl Future<Output = ()>,
) -> Result<PathBuf, UpdateError> {
    let target = folder.join(&asset.name);
    if asset.name.contains(['/', '\\']) || asset.name.starts_with('.') {
        return Err(UpdateError::new(
            UpdateProblem::Archive,
            "the asset name is not a plain file name",
        ));
    }
    tokio::fs::create_dir_all(folder)
        .await
        .map_err(|e| UpdateError::io("the downloads folder", &e))?;
    let part = folder.join(format!("{}.part", asset.name));
    let result = tokio::select! {
        result = fetch(channel, asset, &part, &mut progress) => result,
        () = stop => Err(UpdateError::new(
            UpdateProblem::Cancelled,
            "the download of the engine was cancelled",
        )),
    };
    match result {
        Ok(()) => {
            tokio::fs::rename(&part, &target)
                .await
                .map_err(|e| UpdateError::io("the download", &e))?;
            Ok(target)
        }
        Err(error) => {
            let _ = tokio::fs::remove_file(&part).await;
            Err(error)
        }
    }
}

async fn fetch(
    channel: &ReleaseChannel,
    asset: &EngineAsset,
    part: &Path,
    progress: &mut impl FnMut(u64, Option<u64>),
) -> Result<(), UpdateError> {
    let failed =
        |e: reqwest::Error| UpdateError::new(UpdateProblem::Network, format!("{}: {e}", asset.url));
    let mut response = channel
        .client
        .get(&asset.url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(failed)?;
    let mut file = tokio::fs::File::create(part)
        .await
        .map_err(|e| UpdateError::io("the download", &e))?;
    let mut hasher = Sha256::new();
    let mut done = 0u64;
    while let Some(chunk) = response.chunk().await.map_err(failed)? {
        done += chunk.len() as u64;
        if done > asset.size {
            return Err(UpdateError::new(
                UpdateProblem::Hash,
                format!("{} is larger than its manifest says", asset.name),
            ));
        }
        hasher.update(&chunk);
        file.write_all(&chunk)
            .await
            .map_err(|e| UpdateError::io("the download", &e))?;
        progress(done, Some(asset.size));
    }
    file.flush()
        .await
        .map_err(|e| UpdateError::io("the download", &e))?;
    if done != asset.size {
        return Err(UpdateError::new(
            UpdateProblem::Hash,
            format!(
                "{} is {done} bytes, the manifest says {}",
                asset.name, asset.size
            ),
        ));
    }
    let digest = hex(&hasher.finalize());
    if digest != asset.sha256.0 {
        return Err(UpdateError::new(
            UpdateProblem::Hash,
            format!("the SHA-256 of {} does not match its manifest", asset.name),
        ));
    }
    Ok(())
}
