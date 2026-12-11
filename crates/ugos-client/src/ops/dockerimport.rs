//! Copy an image from a registry onto the NAS and load it.
//!
//! UGOS cannot pull an image whose name carries a registry host, so the
//! image is fetched here, uploaded as an archive and loaded from that path.
//! The archive is deleted afterwards, on the NAS and locally.

use std::time::Duration;

use serde::Serialize;

use crate::api::docker::DockerApi;
use crate::api::files::FilesApi;
use crate::api::kvm::create_scratch_file;
use crate::client::UgosClient;
use crate::error::{Result, UgosError};
use crate::registry::{ImageRef, Platform, Registry, RegistryLogin};
use crate::types::docker::DockerImage;

/// What to import and where the archive goes.
#[derive(Debug, Clone)]
pub struct ImportRequest {
    /// Image reference, for example `ghcr.io/owner/app:1.0`.
    pub image: String,
    /// Platform to take from a multi-platform image.
    pub platform: String,
    /// Directory on the NAS that holds the archive while UGOS loads it.
    pub nas_dir: String,
    /// Keep the archive on the NAS after loading.
    pub keep: bool,
    /// Login for a private image.
    pub login: Option<RegistryLogin>,
    /// How long to wait for the image to appear after the load started.
    pub wait: Duration,
}

/// The step an import is in, for progress output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Downloading from the registry; amounts are bytes.
    Fetch,
    /// Uploading the archive to the NAS; amounts are bytes.
    Upload,
    /// Waiting for UGOS to list the image; amounts are seconds waited and allowed.
    Load,
}

/// The outcome of an import.
#[derive(Debug, Clone, Serialize)]
pub struct ImportReport {
    /// The reference as Docker lists it, if it has a tag.
    pub tag: Option<String>,
    /// Platform that was taken.
    pub platform: String,
    /// Image ID (`sha256:` of the configuration).
    pub image_id: String,
    /// Digest of the platform manifest.
    pub manifest_digest: String,
    /// Size of the archive in bytes; 0 when nothing had to be fetched.
    pub archive_bytes: u64,
    /// `true` when the NAS already had this image and nothing was copied.
    pub already_present: bool,
    /// Path of the archive on the NAS when it was kept.
    pub kept_archive: Option<String>,
}

/// Fetch, upload and load an image.
///
/// Checks the reference and the platform before anything is sent. When an
/// image with the same ID is already on the NAS, nothing is copied. The
/// archive is deleted from the NAS after loading unless `keep` is set, and
/// also when loading fails, so a failed run leaves nothing behind.
///
/// # Errors
///
/// Returns [`UgosError::ParameterError`] for a malformed reference or
/// platform, the registry's refusal, a digest mismatch, an upload or load
/// failure, or [`UgosError::OperationFailed`] when UGOS does not list the
/// image within `wait`.
pub async fn import(
    client: &UgosClient,
    request: &ImportRequest,
    progress: &(dyn Fn(Stage, u64, u64) + Send + Sync),
) -> Result<ImportReport> {
    let image = ImageRef::parse(&request.image)?;
    let platform = Platform::parse(&request.platform)?;
    let nas_dir = request.nas_dir.trim_end_matches('/');
    if !nas_dir.starts_with('/') || nas_dir.contains("/../") || nas_dir.ends_with("/..") {
        return Err(UgosError::ParameterError(format!(
            "'{}' is not an absolute directory on the NAS",
            request.nas_dir
        )));
    }
    let tag = image.tagged();
    let mut registry = Registry::new(image, request.login.clone())?;
    let resolved = registry.resolve(&platform).await?;
    let image_id = resolved.config.digest.clone();

    let mut report = ImportReport {
        tag: tag.clone(),
        platform: platform.to_string(),
        image_id: image_id.clone(),
        manifest_digest: resolved.manifest_digest.clone(),
        archive_bytes: 0,
        already_present: false,
        kept_archive: None,
    };
    let before = all_images(client).await?;
    if before
        .iter()
        .any(|i| present(i, &image_id, &resolved.manifest_digest, tag.as_deref()))
    {
        report.already_present = true;
        return Ok(report);
    }

    let short = image_id
        .trim_start_matches("sha256:")
        .get(..12)
        .unwrap_or("image");
    let file_name = format!("ugos-import-{short}.tar");
    let (scratch, local) = create_scratch_file(&file_name)?;
    let result = async {
        registry
            .write_archive(&resolved, &local, &|done, total| {
                progress(Stage::Fetch, done, total);
            })
            .await?;
        report.archive_bytes = std::fs::metadata(&local)
            .map_err(|e| UgosError::io(format!("reading '{}'", local.display()), e))?
            .len();
        client
            .fs_upload_with_progress(&local, nas_dir, &|done, total| {
                progress(Stage::Upload, done, total);
            })
            .await
    }
    .await;
    let _ = std::fs::remove_file(&local);
    let _ = std::fs::remove_dir(&scratch);
    let placed = result?;

    let loaded = load_and_wait(client, &placed, &report, request.wait, progress).await;
    if request.keep {
        report.kept_archive = Some(placed);
    } else {
        let removed = client.fs_remove(std::slice::from_ref(&placed), true).await;
        if let (Ok(()), Err(e)) = (&loaded, removed) {
            return Err(UgosError::OperationFailed(format!(
                "the image is loaded, but the archive {placed} could not be deleted: {e}"
            )));
        }
    }
    loaded?;
    Ok(report)
}

async fn load_and_wait(
    client: &UgosClient,
    placed: &str,
    report: &ImportReport,
    wait: Duration,
    progress: &(dyn Fn(Stage, u64, u64) + Send + Sync),
) -> Result<()> {
    client.docker_image_load_path(placed).await?;
    // LoadPath answers before the image is listed; on kirk it took up to a
    // minute for an 850 MiB image.
    let start = std::time::Instant::now();
    loop {
        let listed = all_images(client).await?;
        if listed.iter().any(|i| {
            present(
                i,
                &report.image_id,
                &report.manifest_digest,
                report.tag.as_deref(),
            )
        }) {
            return Ok(());
        }
        let waited = start.elapsed();
        progress(Stage::Load, waited.as_secs(), wait.as_secs());
        if waited >= wait {
            return Err(UgosError::OperationFailed(format!(
                "UGOS did not list {} within {} s after loading {placed}",
                report.tag.as_deref().unwrap_or(&report.image_id),
                wait.as_secs()
            )));
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}

async fn all_images(client: &UgosClient) -> Result<Vec<DockerImage>> {
    Ok(client
        .docker_image_list(1, 1000)
        .await?
        .result
        .unwrap_or_default())
}

/// Whether a listed image is the one being imported.
///
/// The classic Docker store uses the configuration digest as the ID; the
/// containerd store uses the manifest digest. A tag alone is not enough: an
/// older build may carry it.
fn present(listed: &DockerImage, config: &str, manifest: &str, tag: Option<&str>) -> bool {
    let id_matches = listed.image_id == config || listed.image_id == manifest;
    let tag_matches = tag.is_none_or(|t| {
        listed.image_ref == t || format!("{}:{}", listed.image_name, listed.image_version) == t
    });
    id_matches && tag_matches
}

#[cfg(test)]
mod tests {
    use super::present;
    use crate::types::docker::DockerImage;

    fn listed(id: &str, name: &str, version: &str) -> DockerImage {
        DockerImage {
            image_id: id.into(),
            image_ref: String::new(),
            image_name: name.into(),
            image_size: 0,
            image_version: version.into(),
            status: 1,
            create: 0,
        }
    }

    #[test]
    fn the_same_id_and_tag_is_present() {
        let i = listed("sha256:c", "ghcr.io/o/a", "1.0");
        assert!(present(&i, "sha256:c", "sha256:m", Some("ghcr.io/o/a:1.0")));
        let m = listed("sha256:m", "ghcr.io/o/a", "1.0");
        assert!(present(&m, "sha256:c", "sha256:m", Some("ghcr.io/o/a:1.0")));
    }

    #[test]
    fn an_older_build_with_the_tag_is_not() {
        let i = listed("sha256:old", "ghcr.io/o/a", "1.0");
        assert!(!present(
            &i,
            "sha256:c",
            "sha256:m",
            Some("ghcr.io/o/a:1.0")
        ));
    }

    #[test]
    fn the_same_id_under_another_tag_is_not() {
        let i = listed("sha256:c", "ghcr.io/o/a", "0.9");
        assert!(!present(
            &i,
            "sha256:c",
            "sha256:m",
            Some("ghcr.io/o/a:1.0")
        ));
        assert!(present(&i, "sha256:c", "sha256:m", None));
    }
}
