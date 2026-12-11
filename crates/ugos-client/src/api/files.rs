//! File manager API.
//!
//! Listing and the write operations live on the v2 API and require the
//! encrypted transport; volumes and the upload endpoints are v1 and plain.

use crate::client::UgosClient;
use crate::error::{Result, UgosError};
use crate::types::common::ResultWrapper;
use crate::types::files::{DirListing, FileEntry, Volume};

/// File manager operations.
#[allow(clippy::module_name_repetitions)]
pub trait FilesApi {
    /// List a directory.
    fn fs_list(&self, path: &str) -> impl Future<Output = Result<Vec<FileEntry>>> + Send;
    /// List the storage volumes.
    fn fs_volumes(&self) -> impl Future<Output = Result<Vec<Volume>>> + Send;
    /// Create a directory, named by its full target path.
    fn fs_mkdir(&self, path: &str) -> impl Future<Output = Result<()>> + Send;
    /// Delete paths. Without `forever` they go to the recycle bin.
    fn fs_remove(&self, paths: &[String], forever: bool)
    -> impl Future<Output = Result<()>> + Send;
    /// Rename a single entry.
    fn fs_rename(&self, path: &str, new_name: &str) -> impl Future<Output = Result<()>> + Send;

    /// Download a file to a local path.
    ///
    /// `progress` is called with the bytes written so far.
    fn fs_download(
        &self,
        remote: &str,
        local: &std::path::Path,
        progress: &(dyn Fn(u64) + Send + Sync),
    ) -> impl Future<Output = Result<u64>> + Send;

    /// Upload a local file into a directory on the NAS.
    ///
    /// Returns the path the file landed at.
    fn fs_upload(
        &self,
        local: &std::path::Path,
        remote_dir: &str,
    ) -> impl Future<Output = Result<String>> + Send;

    /// Upload a local file like [`FilesApi::fs_upload`], reporting progress.
    ///
    /// The file goes in pieces of [`UPLOAD_PIECE`] bytes, so memory stays flat
    /// whatever its size. `progress` is called after each piece with the bytes
    /// sent so far and the total.
    fn fs_upload_with_progress(
        &self,
        local: &std::path::Path,
        remote_dir: &str,
        progress: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> impl Future<Output = Result<String>> + Send;
}

/// Largest piece of a file sent in one request.
///
/// The web UI grows its pieces up to 50 MiB on a local network and never
/// beyond 100 MiB. A fixed 32 MiB stays under both and keeps the memory of a
/// large upload bounded. Sending the whole file in one body failed for an
/// 884 MB archive (`fileUploadV2 failed`).
pub const UPLOAD_PIECE: u64 = 32 * 1024 * 1024;

/// Split `size` bytes into `(begin, length)` pieces of at most `piece` bytes.
///
/// An empty file is one empty piece: the server still has to create it.
#[must_use]
pub fn upload_pieces(size: u64, piece: u64) -> Vec<(u64, u64)> {
    if size == 0 || piece == 0 {
        return vec![(0, size)];
    }
    (0..size.div_ceil(piece))
        .map(|i| {
            let begin = i * piece;
            (begin, piece.min(size - begin))
        })
        .collect()
}

impl FilesApi for UgosClient {
    async fn fs_list(&self, path: &str) -> Result<Vec<FileEntry>> {
        let body = serde_json::json!({
            "path": path,
            "page": 1,
            "limit": 1000,
            "is_shield_recycle": false,
        });
        let listing: DirListing = self
            .post_encrypted("v2/filemgr/getDirFileListV2", &body)
            .await?;
        Ok(listing.right_files.files.unwrap_or_default())
    }

    async fn fs_volumes(&self) -> Result<Vec<Volume>> {
        let resp: ResultWrapper<Vec<Volume>> = self.get("filemgr/getVolumes").await?;
        Ok(resp.result)
    }

    async fn fs_mkdir(&self, path: &str) -> Result<()> {
        // The full target path, not a parent plus a name — the latter fails
        // with 1365.
        let body = serde_json::json!({"path": path});
        let _: serde_json::Value = self
            .post_encrypted("v2/filemgr/createFolder", &body)
            .await?;
        Ok(())
    }

    async fn fs_remove(&self, paths: &[String], forever: bool) -> Result<()> {
        let body = serde_json::json!({"paths": paths, "forever": forever});
        let _: serde_json::Value = self.post_encrypted("v2/filemgr/delPaths", &body).await?;
        Ok(())
    }

    async fn fs_rename(&self, path: &str, new_name: &str) -> Result<()> {
        let body = serde_json::json!({"path": path, "new_name": new_name});
        let _: serde_json::Value = self.post_encrypted("v2/filemgr/rename", &body).await?;
        Ok(())
    }

    async fn fs_download(
        &self,
        remote: &str,
        local: &std::path::Path,
        progress: &(dyn Fn(u64) + Send + Sync),
    ) -> Result<u64> {
        use std::io::Write;

        // The v1 endpoint answers with the file itself and takes plain
        // requests, so no token dance is needed here.
        let mut resp = self
            .get_bytes("filemgr/downloadFile", &[("paths", remote)])
            .await?;

        // Beside the target first, then over it. `File::create` truncated the
        // existing file before the first byte had arrived, so an abort deleted
        // the very copy it was meant to replace.
        let temp = local.with_file_name(format!(
            "{}.part",
            local
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("download")
        ));

        let transfer = async {
            let mut out = std::fs::File::create(&temp)
                .map_err(|e| UgosError::io(format!("creating '{}'", temp.display()), e))?;
            let mut written = 0u64;
            while let Some(chunk) = resp.chunk().await? {
                out.write_all(&chunk)
                    .map_err(|e| UgosError::io("writing download", e))?;
                written += chunk.len() as u64;
                progress(written);
            }
            out.sync_all()
                .map_err(|e| UgosError::io(format!("flushing '{}'", temp.display()), e))?;
            Ok::<u64, UgosError>(written)
        }
        .await;

        let written = match transfer {
            Ok(written) => written,
            Err(e) => {
                let _ = std::fs::remove_file(&temp);
                return Err(e);
            }
        };

        std::fs::rename(&temp, local)
            .map_err(|e| UgosError::io(format!("moving into '{}'", local.display()), e))?;
        Ok(written)
    }

    async fn fs_upload(&self, local: &std::path::Path, remote_dir: &str) -> Result<String> {
        self.fs_upload_with_progress(local, remote_dir, &|_, _| {})
            .await
    }

    async fn fs_upload_with_progress(
        &self,
        local: &std::path::Path,
        remote_dir: &str,
        progress: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> Result<String> {
        use std::io::Read;

        let name = local
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| UgosError::Encryption("source has no file name".into()))?;

        let meta = std::fs::metadata(local)
            .map_err(|e| UgosError::io(format!("reading '{}'", local.display()), e))?;
        let size = meta.len();
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());

        // Step one announces the transfer; step two repeats the same uuid.
        let uuid = upload_uuid()?;
        let form = reqwest::multipart::Form::new()
            .text("uuid", uuid.clone())
            .text("dir", remote_dir.to_owned())
            .text("action_type", "0")
            .text("size", size.to_string())
            .text("begin_size", "0")
            .text("current_size", "0")
            .text("change_time", mtime.to_string())
            .text("filename", name.clone())
            .text("resume", "true")
            .text("first_request", "true");
        let announced: Result<serde_json::Value> =
            self.post_multipart("filemgr/fileUpload", form).await;
        let _ = announced
            .map_err(|e| UgosError::OperationFailed(format!("upload handshake rejected: {e}")))?;

        // Step two sends the bytes piece by piece, with the metadata repeated
        // in a `ug-param` header. `begin_size` is where the piece starts and
        // `current_size` its length, as in the web UI. `dir` is URL-encoded in
        // there, unlike in step one.
        let mut file = std::fs::File::open(local)
            .map_err(|e| UgosError::io(format!("reading '{}'", local.display()), e))?;
        let mut placed = serde_json::Value::Null;
        for (begin, length) in upload_pieces(size, UPLOAD_PIECE) {
            let capacity = usize::try_from(length)
                .map_err(|_| UgosError::Encryption("piece too large for memory".to_owned()))?;
            let mut bytes = vec![0u8; capacity];
            file.read_exact(&mut bytes)
                .map_err(|e| UgosError::io(format!("reading '{}'", local.display()), e))?;
            let ug_param = serde_json::json!({
                "uuid": uuid,
                "file_name": name,
                "action_type": 0,
                "size": size,
                "current_size": length,
                "resume": true,
                "dir": crate::crypto::urlencode_component(remote_dir),
                "change_time": mtime,
                "is_live_photo": false,
                "first_request": false,
                "begin_size": begin,
            });
            let sent: Result<serde_json::Value> = self
                .post_bytes("filemgr/fileUploadV2", bytes, &name, &ug_param)
                .await;
            placed = sent.map_err(|e| {
                UgosError::OperationFailed(format!(
                    "sending file contents failed at byte {begin} of {size}: {e}"
                ))
            })?;
            progress(begin + length, size);
        }

        Ok(placed
            .get("result")
            .and_then(|v| v.as_str())
            .map_or_else(|| format!("{remote_dir}/{name}"), ToOwned::to_owned))
    }
}

/// Build the identifier the upload handshake expects.
///
/// The web UI uses `<uuid>_<n>_<random>`; only uniqueness appears to matter.
///
/// # Errors
///
/// Returns [`UgosError::Encryption`] if the system has no random numbers.
fn upload_uuid() -> Result<String> {
    let mut raw = [0u8; 24];
    getrandom::fill(&mut raw).map_err(|e| UgosError::Encryption(format!("random: {e}")))?;
    let h = hex::encode(raw);
    Ok(format!(
        "{}-{}-{}-{}-{}_1_{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32],
        &h[32..]
    ))
}

#[cfg(test)]
mod piece_tests {
    use super::upload_pieces;

    #[test]
    fn pieces_cover_the_file_without_gaps() {
        assert_eq!(upload_pieces(10, 4), vec![(0, 4), (4, 4), (8, 2)]);
        assert_eq!(upload_pieces(8, 4), vec![(0, 4), (4, 4)]);
        assert_eq!(upload_pieces(3, 4), vec![(0, 3)]);
    }

    #[test]
    fn an_empty_file_is_one_empty_piece() {
        assert_eq!(upload_pieces(0, 4), vec![(0, 0)]);
    }

    #[test]
    fn a_large_file_sums_to_its_size() {
        let size = 927_461_888;
        let pieces = upload_pieces(size, super::UPLOAD_PIECE);
        assert_eq!(pieces.len(), 28);
        assert_eq!(pieces.iter().map(|p| p.1).sum::<u64>(), size);
        assert!(pieces.windows(2).all(|w| w[0].0 + w[0].1 == w[1].0));
    }
}
