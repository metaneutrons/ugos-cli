//! Fetching an image from an OCI registry into an archive for `docker load`.
//!
//! UGOS refuses to pull an image whose name carries a registry host ("image
//! name contains special characters"), and switching its registry source
//! failed on kirk even for public images. The client therefore fetches the
//! image itself and hands UGOS an archive to load.
//!
//! The archive is the format `docker save` writes: one file per blob and a
//! `manifest.json` naming the configuration, the tag and the layers in order.
//! Every blob is checked against its digest and its size while it is written,
//! so a corrupted download never reaches the NAS.

use std::io::Write;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::error::{Result, UgosError};

/// Media types accepted for a manifest or an index, most specific first.
const MANIFEST_ACCEPT: &str = "application/vnd.oci.image.index.v1+json, \
    application/vnd.docker.distribution.manifest.list.v2+json, \
    application/vnd.oci.image.manifest.v1+json, \
    application/vnd.docker.distribution.manifest.v2+json";

/// Largest file a ustar header can describe: eleven octal digits.
const TAR_MAX_SIZE: u64 = 0o777_7777_7777;

/// Where an image lives and which version of it is meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRef {
    /// Registry host, `registry-1.docker.io` for Docker Hub.
    pub registry: String,
    /// Repository path inside the registry, `library/nginx` for `nginx`.
    pub repository: String,
    /// Tag or digest.
    pub reference: Reference,
    /// The name as Docker shows it, without tag or digest: `nginx`,
    /// `ghcr.io/owner/app`.
    pub name: String,
}

/// A tag or a content digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// A tag such as `1.2.3`.
    Tag(String),
    /// A digest such as `sha256:…`.
    Digest(String),
}

impl Reference {
    /// The text that goes into a manifest URL.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tag(t) | Self::Digest(t) => t,
        }
    }
}

impl ImageRef {
    /// Parse a reference the way `docker pull` reads it.
    ///
    /// The first path component is a registry host when it contains a dot or
    /// a colon or is `localhost`; otherwise the image is on Docker Hub, and a
    /// name without a slash lives under `library/`. Without tag or digest the
    /// tag is `latest`.
    ///
    /// # Errors
    ///
    /// Returns [`UgosError::ParameterError`] for an empty or malformed
    /// reference.
    pub fn parse(input: &str) -> Result<Self> {
        let bad = |why: &str| UgosError::ParameterError(format!("image '{input}': {why}"));
        let input_trimmed = input.trim();
        if input_trimmed.is_empty() || input_trimmed.contains(char::is_whitespace) {
            return Err(bad("expected a reference such as ghcr.io/owner/app:1.0"));
        }

        let (rest, digest) = match input_trimmed.split_once('@') {
            Some((name, digest)) => {
                let hex = digest
                    .strip_prefix("sha256:")
                    .ok_or_else(|| bad("only sha256 digests are supported"))?;
                if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(bad("the digest is not 64 hex digits"));
                }
                (name, Some(digest.to_ascii_lowercase()))
            }
            None => (input_trimmed, None),
        };

        let last_slash = rest.rfind('/').map_or(0, |i| i + 1);
        let (path, tag) = rest[last_slash..].rfind(':').map_or((rest, None), |i| {
            let split = last_slash + i;
            (&rest[..split], Some(&rest[split + 1..]))
        });
        if path.is_empty() || path.starts_with('/') || path.ends_with('/') || path.contains("//") {
            return Err(bad("the repository name is empty or malformed"));
        }
        if tag.is_some_and(str::is_empty) {
            return Err(bad("the tag after ':' is empty"));
        }

        let (registry, repository, name) = match path.split_once('/') {
            Some((first, remainder))
                if first.contains('.') || first.contains(':') || first == "localhost" =>
            {
                let registry = if first == "docker.io" {
                    "registry-1.docker.io".to_owned()
                } else {
                    first.to_owned()
                };
                let repository = if first == "docker.io" && !remainder.contains('/') {
                    format!("library/{remainder}")
                } else {
                    remainder.to_owned()
                };
                let name = if first == "docker.io" {
                    remainder
                        .strip_prefix("library/")
                        .unwrap_or(remainder)
                        .to_owned()
                } else {
                    path.to_owned()
                };
                (registry, repository, name)
            }
            _ => {
                let repository = if path.contains('/') {
                    path.to_owned()
                } else {
                    format!("library/{path}")
                };
                let name = path.strip_prefix("library/").unwrap_or(path).to_owned();
                ("registry-1.docker.io".to_owned(), repository, name)
            }
        };
        if repository.bytes().any(|b| b.is_ascii_uppercase()) {
            return Err(bad("repository names are lower case"));
        }

        let reference = match (digest, tag) {
            (Some(d), _) => Reference::Digest(d),
            (None, Some(t)) => Reference::Tag(t.to_owned()),
            (None, None) => Reference::Tag("latest".to_owned()),
        };
        Ok(Self {
            registry,
            repository,
            reference,
            name,
        })
    }

    /// `name:tag` as Docker lists it, or `None` for a digest reference.
    #[must_use]
    pub fn tagged(&self) -> Option<String> {
        match &self.reference {
            Reference::Tag(t) => Some(format!("{}:{t}", self.name)),
            Reference::Digest(_) => None,
        }
    }
}

/// Operating system and CPU an image is built for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Platform {
    /// `linux`.
    pub os: String,
    /// `amd64`, `arm64`, …
    pub architecture: String,
    /// `v8` for arm64, `v7` for arm, if given.
    pub variant: Option<String>,
}

impl Platform {
    /// Parse `os/arch` or `os/arch/variant`.
    ///
    /// # Errors
    ///
    /// Returns [`UgosError::ParameterError`] when the text has another shape.
    pub fn parse(input: &str) -> Result<Self> {
        let parts: Vec<&str> = input.split('/').collect();
        let valid = |s: &&str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric());
        match parts.as_slice() {
            [os, arch] if valid(os) && valid(arch) => Ok(Self {
                os: (*os).to_owned(),
                architecture: (*arch).to_owned(),
                variant: None,
            }),
            [os, arch, variant] if valid(os) && valid(arch) && valid(variant) => Ok(Self {
                os: (*os).to_owned(),
                architecture: (*arch).to_owned(),
                variant: Some((*variant).to_owned()),
            }),
            _ => Err(UgosError::ParameterError(format!(
                "platform '{input}': expected os/arch such as linux/amd64"
            ))),
        }
    }

    /// Whether an index entry fits. arm64 without a variant also takes `v8`.
    fn matches(&self, other: &ManifestPlatform) -> bool {
        if self.os != other.os || self.architecture != other.architecture {
            return false;
        }
        match (&self.variant, &other.variant) {
            (None, None) => true,
            (None, Some(v)) => self.architecture == "arm64" && v == "v8",
            (Some(want), have) => have.as_deref() == Some(want.as_str()),
        }
    }
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.os, self.architecture)?;
        if let Some(v) = &self.variant {
            write!(f, "/{v}")?;
        }
        Ok(())
    }
}

/// Registry login for a private image.
#[derive(Clone)]
pub struct RegistryLogin {
    /// User name.
    pub user: String,
    /// Password or token.
    pub password: String,
}

impl std::fmt::Debug for RegistryLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegistryLogin")
            .field("user", &self.user)
            .field("password", &"<redacted>")
            .finish()
    }
}

/// The image a reference resolved to for one platform.
#[derive(Debug, Clone)]
pub struct Resolved {
    /// Digest of the platform manifest.
    pub manifest_digest: String,
    /// Digest of the configuration, which Docker uses as the image ID.
    pub config: Descriptor,
    /// Layers, bottom first.
    pub layers: Vec<Descriptor>,
}

impl Resolved {
    /// Bytes to download: configuration and layers.
    #[must_use]
    pub fn total_size(&self) -> u64 {
        self.config.size + self.layers.iter().map(|l| l.size).sum::<u64>()
    }
}

/// A blob in a manifest.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Descriptor {
    /// Media type.
    #[serde(default)]
    pub media_type: String,
    /// `sha256:…`.
    pub digest: String,
    /// Size in bytes.
    pub size: u64,
    #[serde(default)]
    platform: Option<ManifestPlatform>,
}

#[derive(Debug, Clone, Deserialize)]
struct ManifestPlatform {
    #[serde(default)]
    architecture: String,
    #[serde(default)]
    os: String,
    #[serde(default)]
    variant: Option<String>,
}

/// Answer of a token endpoint; registries use either field.
#[derive(Deserialize)]
struct Token {
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    access_token: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    #[serde(default)]
    media_type: Option<String>,
    #[serde(default)]
    config: Option<Descriptor>,
    #[serde(default)]
    layers: Option<Vec<Descriptor>>,
    #[serde(default)]
    manifests: Option<Vec<Descriptor>>,
}

/// A connection to one registry for one repository.
pub struct Registry {
    http: reqwest::Client,
    image: ImageRef,
    login: Option<RegistryLogin>,
    bearer: Option<String>,
}

impl Registry {
    /// Prepare requests for `image`. Nothing is sent yet.
    ///
    /// # Errors
    ///
    /// Returns [`UgosError::Encryption`] if the HTTP client cannot be built.
    pub fn new(image: ImageRef, login: Option<RegistryLogin>) -> Result<Self> {
        // A separate client: the NAS client carries cookies and a pinned
        // certificate, neither of which belongs on a request to a registry.
        // reqwest panics without an installed provider; an Err only means
        // one is installed already.
        let _ = crate::tls::provider().install_default();
        // No overall timeout: a layer can take minutes. A stalled connection
        // still ends.
        let http = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(30))
            .read_timeout(std::time::Duration::from_secs(120))
            .build()
            .map_err(|e| UgosError::Encryption(format!("HTTP client build: {e}")))?;
        Ok(Self {
            http,
            image,
            login,
            bearer: None,
        })
    }

    /// The image this registry serves.
    #[must_use]
    pub const fn image(&self) -> &ImageRef {
        &self.image
    }

    fn url(&self, kind: &str, reference: &str) -> String {
        format!(
            "https://{}/v2/{}/{kind}/{reference}",
            self.image.registry, self.image.repository
        )
    }

    /// GET with the current credentials; after a 401, fetch a token as the
    /// `WWW-Authenticate` header says and try once more.
    async fn get(&mut self, url: &str, accept: Option<&str>) -> Result<reqwest::Response> {
        for attempt in 0..2 {
            let mut req = self.http.get(url);
            if let Some(a) = accept {
                req = req.header(reqwest::header::ACCEPT, a);
            }
            if let Some(token) = &self.bearer {
                req = req.bearer_auth(token);
            } else if let Some(login) = &self.login {
                req = req.basic_auth(&login.user, Some(&login.password));
            }
            let resp = req.send().await?;
            if resp.status() == reqwest::StatusCode::UNAUTHORIZED && attempt == 0 {
                let challenge = resp
                    .headers()
                    .get(reqwest::header::WWW_AUTHENTICATE)
                    .and_then(|v| v.to_str().ok())
                    .map_or_else(String::new, ToOwned::to_owned);
                self.authenticate(&challenge).await?;
                continue;
            }
            return match resp.status() {
                s if s.is_success() => Ok(resp),
                reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
                    Err(UgosError::Refused(format!(
                        "{} refused access to {} ({}); a private image needs \
                         --registry-user and a token that may read packages",
                        self.image.registry,
                        self.image.repository,
                        resp.status()
                    )))
                }
                reqwest::StatusCode::NOT_FOUND => Err(UgosError::NotFound {
                    kind: "image",
                    name: format!(
                        "{}/{}:{}",
                        self.image.registry,
                        self.image.repository,
                        self.image.reference.as_str()
                    ),
                }),
                s => Err(UgosError::OperationFailed(format!(
                    "{} answered {s} for {url}",
                    self.image.registry
                ))),
            };
        }
        Err(UgosError::OperationFailed(format!(
            "{} kept asking for credentials",
            self.image.registry
        )))
    }

    async fn authenticate(&mut self, challenge: &str) -> Result<()> {
        let Some(params) = challenge.strip_prefix("Bearer ") else {
            // Basic or nothing: the next attempt sends the login, if any.
            if self.login.is_none() {
                return Err(UgosError::Refused(format!(
                    "{} needs a login; pass --registry-user",
                    self.image.registry
                )));
            }
            return Ok(());
        };
        let fields = parse_challenge(params);
        let realm = fields
            .iter()
            .find(|(k, _)| k == "realm")
            .map(|(_, v)| v.clone())
            .ok_or_else(|| {
                UgosError::OperationFailed(format!(
                    "{} sent a Bearer challenge without realm",
                    self.image.registry
                ))
            })?;
        let mut query: Vec<(String, String)> =
            fields.into_iter().filter(|(k, _)| k == "service").collect();
        query.push((
            "scope".to_owned(),
            format!("repository:{}:pull", self.image.repository),
        ));
        let mut req = self.http.get(&realm).query(&query);
        if let Some(login) = &self.login {
            req = req.basic_auth(&login.user, Some(&login.password));
        }
        let resp = req.send().await?;
        if !resp.status().is_success() {
            return Err(UgosError::Refused(format!(
                "{} refused a token for {} ({})",
                self.image.registry,
                self.image.repository,
                resp.status()
            )));
        }
        let body: Token = resp.json().await?;
        self.bearer = body.token.or(body.access_token);
        if self.bearer.is_none() {
            return Err(UgosError::OperationFailed(format!(
                "{} answered the token request without a token",
                self.image.registry
            )));
        }
        Ok(())
    }

    async fn manifest(&mut self, reference: &str) -> Result<(Manifest, String)> {
        let url = self.url("manifests", reference);
        let resp = self.get(&url, Some(MANIFEST_ACCEPT)).await?;
        let header_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(ToOwned::to_owned);
        let bytes = resp.bytes().await?;
        let digest = format!("sha256:{}", hex::encode(Sha256::digest(&bytes)));
        if reference.starts_with("sha256:") && reference != digest {
            return Err(UgosError::OperationFailed(format!(
                "manifest {reference} arrived with digest {digest}"
            )));
        }
        let mut manifest: Manifest = serde_json::from_slice(&bytes)?;
        if manifest.media_type.is_none() {
            manifest.media_type = header_type;
        }
        Ok((manifest, digest))
    }

    /// Find the manifest for `platform`, following an index if there is one.
    ///
    /// # Errors
    ///
    /// Returns [`UgosError::NotFound`] when the image has no build for the
    /// platform, and the appropriate error when the registry refuses.
    pub async fn resolve(&mut self, platform: &Platform) -> Result<Resolved> {
        let reference = self.image.reference.as_str().to_owned();
        let (mut manifest, mut digest) = self.manifest(&reference).await?;
        if let Some(entries) = manifest.manifests.take() {
            let offered: Vec<String> = entries
                .iter()
                .filter_map(|e| e.platform.as_ref())
                .filter(|p| p.os != "unknown")
                .map(|p| {
                    p.variant.as_ref().map_or_else(
                        || format!("{}/{}", p.os, p.architecture),
                        |v| format!("{}/{}/{v}", p.os, p.architecture),
                    )
                })
                .collect();
            let chosen = entries
                .into_iter()
                .find(|e| e.platform.as_ref().is_some_and(|p| platform.matches(p)))
                .ok_or_else(|| UgosError::NotFound {
                    kind: "platform",
                    name: format!("{platform} (the image offers {})", offered.join(", ")),
                })?;
            (manifest, digest) = self.manifest(&chosen.digest).await?;
        }
        let config = manifest.config.ok_or_else(|| {
            UgosError::OperationFailed("the manifest names no configuration".to_owned())
        })?;
        let layers = manifest.layers.unwrap_or_default();
        if layers.is_empty() {
            return Err(UgosError::OperationFailed(
                "the manifest names no layers".to_owned(),
            ));
        }
        Ok(Resolved {
            manifest_digest: digest,
            config,
            layers,
        })
    }

    /// Write the resolved image as a `docker load` archive to `dest`.
    ///
    /// `progress` is called with the bytes downloaded so far and the total.
    /// Each blob is checked against its digest and size before the next one
    /// starts; a mismatch stops with an error and leaves `dest` incomplete,
    /// for the caller to delete.
    ///
    /// # Errors
    ///
    /// Returns the appropriate [`UgosError`] on a refused request, a digest
    /// or size mismatch, or a local write failure.
    pub async fn write_archive(
        &mut self,
        resolved: &Resolved,
        dest: &Path,
        progress: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> Result<()> {
        let total = resolved.total_size();
        let mut done = 0u64;
        let mut out = std::io::BufWriter::new(
            std::fs::File::create(dest)
                .map_err(|e| UgosError::io(format!("creating '{}'", dest.display()), e))?,
        );

        let config_name = format!("{}.json", hex_of(&resolved.config.digest)?);
        self.copy_blob(
            &resolved.config,
            &config_name,
            &mut out,
            &mut done,
            total,
            progress,
        )
        .await?;
        let mut layer_names = Vec::with_capacity(resolved.layers.len());
        for layer in &resolved.layers {
            let name = format!("{}.tar", hex_of(&layer.digest)?);
            self.copy_blob(layer, &name, &mut out, &mut done, total, progress)
                .await?;
            layer_names.push(name);
        }

        let tags: Vec<String> = self.image.tagged().into_iter().collect();
        let manifest = serde_json::to_vec(&serde_json::json!([{
            "Config": config_name,
            "RepoTags": tags,
            "Layers": layer_names,
        }]))?;
        let io = |e| UgosError::io(format!("writing '{}'", dest.display()), e);
        out.write_all(&tar_header("manifest.json", manifest.len() as u64)?)
            .map_err(io)?;
        out.write_all(&manifest).map_err(io)?;
        out.write_all(&tar_padding(manifest.len() as u64))
            .map_err(io)?;
        out.write_all(&[0u8; 1024]).map_err(io)?;
        out.flush().map_err(io)?;
        Ok(())
    }

    async fn copy_blob(
        &mut self,
        blob: &Descriptor,
        name: &str,
        out: &mut impl Write,
        done: &mut u64,
        total: u64,
        progress: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> Result<()> {
        let io = |e| UgosError::io(format!("writing {name}"), e);
        out.write_all(&tar_header(name, blob.size)?).map_err(io)?;
        let url = self.url("blobs", &blob.digest);
        let mut resp = self.get(&url, None).await?;
        let mut hasher = Sha256::new();
        let mut seen = 0u64;
        while let Some(chunk) = resp.chunk().await? {
            seen += chunk.len() as u64;
            if seen > blob.size {
                return Err(UgosError::OperationFailed(format!(
                    "blob {} is larger than the {} bytes its manifest names",
                    blob.digest, blob.size
                )));
            }
            hasher.update(&chunk);
            out.write_all(&chunk).map_err(io)?;
            *done += chunk.len() as u64;
            progress(*done, total);
        }
        if seen != blob.size {
            return Err(UgosError::OperationFailed(format!(
                "blob {} ended after {seen} of {} bytes",
                blob.digest, blob.size
            )));
        }
        let got = format!("sha256:{}", hex::encode(hasher.finalize()));
        if got != blob.digest {
            return Err(UgosError::OperationFailed(format!(
                "blob {} arrived with digest {got}",
                blob.digest
            )));
        }
        out.write_all(&tar_padding(blob.size)).map_err(io)?;
        Ok(())
    }
}

/// The hex part of a `sha256:` digest, checked.
fn hex_of(digest: &str) -> Result<&str> {
    digest
        .strip_prefix("sha256:")
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| UgosError::OperationFailed(format!("unsupported digest '{digest}'")))
}

/// Split `realm="…",service="…",scope="…"` into pairs.
fn parse_challenge(params: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = params.trim();
    while !rest.is_empty() {
        let Some((key, after)) = rest.split_once('=') else {
            break;
        };
        let key = key.trim().trim_start_matches(',').trim().to_owned();
        let (value, tail) = after.strip_prefix('"').map_or_else(
            || {
                after.split_once(',').map_or_else(
                    || (after.trim().to_owned(), ""),
                    |(v, t)| (v.trim().to_owned(), t),
                )
            },
            |quoted| {
                quoted
                    .split_once('"')
                    .map_or_else(|| (quoted.to_owned(), ""), |(v, t)| (v.to_owned(), t))
            },
        );
        out.push((key, value));
        rest = tail.trim_start_matches(',').trim();
    }
    out
}

/// A ustar header for a regular file.
fn tar_header(name: &str, size: u64) -> Result<[u8; 512]> {
    if name.len() > 99 || !name.is_ascii() {
        return Err(UgosError::OperationFailed(format!(
            "archive entry name '{name}' does not fit a tar header"
        )));
    }
    if size > TAR_MAX_SIZE {
        return Err(UgosError::OperationFailed(format!(
            "archive entry '{name}' has {size} bytes, more than a tar header can hold"
        )));
    }
    let mut h = [0u8; 512];
    h[..name.len()].copy_from_slice(name.as_bytes());
    h[100..108].copy_from_slice(b"0000644\0");
    h[108..116].copy_from_slice(b"0000000\0");
    h[116..124].copy_from_slice(b"0000000\0");
    h[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
    h[136..148].copy_from_slice(b"00000000000\0");
    h[148..156].copy_from_slice(b"        ");
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    let sum: u32 = h.iter().map(|&b| u32::from(b)).sum();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    Ok(h)
}

/// Zero bytes that round `size` up to the next 512-byte block.
fn tar_padding(size: u64) -> Vec<u8> {
    // The remainder is below 512, so the cast cannot truncate.
    #[allow(clippy::cast_possible_truncation)]
    let rest = (size % 512) as usize;
    if rest == 0 {
        Vec::new()
    } else {
        vec![0u8; 512 - rest]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn r(s: &str) -> ImageRef {
        ImageRef::parse(s).unwrap()
    }

    #[test]
    fn a_registry_host_is_kept() {
        let i = r("ghcr.io/metaneutrons/aidesk:0.26.0");
        assert_eq!(i.registry, "ghcr.io");
        assert_eq!(i.repository, "metaneutrons/aidesk");
        assert_eq!(i.reference, Reference::Tag("0.26.0".into()));
        assert_eq!(
            i.tagged().as_deref(),
            Some("ghcr.io/metaneutrons/aidesk:0.26.0")
        );
    }

    #[test]
    fn a_short_name_is_on_docker_hub_under_library() {
        let i = r("nginx");
        assert_eq!(i.registry, "registry-1.docker.io");
        assert_eq!(i.repository, "library/nginx");
        assert_eq!(i.tagged().as_deref(), Some("nginx:latest"));
        let j = r("docker.io/library/nginx:1.27");
        assert_eq!(j.repository, "library/nginx");
        assert_eq!(j.tagged().as_deref(), Some("nginx:1.27"));
        let k = r("pgsty/silo:v1");
        assert_eq!(k.repository, "pgsty/silo");
        assert_eq!(k.tagged().as_deref(), Some("pgsty/silo:v1"));
    }

    #[test]
    fn a_port_is_not_a_tag() {
        let i = r("localhost:5000/team/app");
        assert_eq!(i.registry, "localhost:5000");
        assert_eq!(i.repository, "team/app");
        assert_eq!(i.reference, Reference::Tag("latest".into()));
    }

    #[test]
    fn a_digest_reference_has_no_tag() {
        let d = format!("sha256:{}", "a".repeat(64));
        let i = r(&format!("ghcr.io/o/a@{d}"));
        assert_eq!(i.reference, Reference::Digest(d));
        assert_eq!(i.tagged(), None);
    }

    #[test]
    fn malformed_references_are_refused() {
        for bad in [
            "",
            "a b",
            "ghcr.io/o/a:",
            "ghcr.io//a",
            "Upper/Case",
            "x@sha256:123",
            "x@md5:abc",
        ] {
            assert!(ImageRef::parse(bad).is_err(), "{bad} was accepted");
        }
    }

    #[test]
    fn platforms_parse_and_match() {
        let amd = Platform::parse("linux/amd64").unwrap();
        let arm = Platform::parse("linux/arm64").unwrap();
        let p = |a: &str, v: Option<&str>| ManifestPlatform {
            architecture: a.into(),
            os: "linux".into(),
            variant: v.map(Into::into),
        };
        assert!(amd.matches(&p("amd64", None)));
        assert!(!amd.matches(&p("arm64", None)));
        assert!(arm.matches(&p("arm64", Some("v8"))));
        assert!(
            !Platform::parse("linux/arm/v7")
                .unwrap()
                .matches(&p("arm", Some("v6")))
        );
        assert!(Platform::parse("amd64").is_err());
        assert!(Platform::parse("linux/amd64/v1/x").is_err());
    }

    #[test]
    fn a_bearer_challenge_is_split() {
        let f = parse_challenge(
            r#"realm="https://ghcr.io/token",service="ghcr.io",scope="repository:o/a:pull""#,
        );
        assert_eq!(f[0], ("realm".into(), "https://ghcr.io/token".into()));
        assert_eq!(f[1], ("service".into(), "ghcr.io".into()));
        assert_eq!(f[2].0, "scope");
    }

    #[test]
    fn the_tar_header_checksum_is_right() {
        let h = tar_header("manifest.json", 1234).unwrap();
        let stored = u32::from_str_radix(std::str::from_utf8(&h[148..154]).unwrap(), 8).unwrap();
        let mut copy = h;
        copy[148..156].copy_from_slice(b"        ");
        assert_eq!(stored, copy.iter().map(|&b| u32::from(b)).sum::<u32>());
        assert_eq!(&h[124..136], b"00000002322\0");
        assert!(tar_header(&"x".repeat(100), 1).is_err());
        assert!(tar_header("big", TAR_MAX_SIZE + 1).is_err());
    }

    #[test]
    fn padding_fills_the_block() {
        assert_eq!(tar_padding(512).len(), 0);
        assert_eq!(tar_padding(1).len(), 511);
        assert_eq!(tar_padding(1025).len(), 511);
    }
}
