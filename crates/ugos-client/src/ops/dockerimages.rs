//! Local images with the containers that use them.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::json;

use crate::api::docker::DockerApi;
use crate::client::UgosClient;
use crate::error::Result;
use crate::types::common::ResultWrapper;
use crate::types::docker::{DockerImage, ImageUse};

/// An image and the containers made from it.
#[derive(Debug, Clone, Serialize)]
pub struct ImageView {
    /// The image.
    pub image: DockerImage,
    /// Names of the containers that use it. Empty for an unused image.
    pub used_by: Vec<String>,
}

/// The containers that use each of the images, by image ID.
///
/// # Errors
///
/// Returns the appropriate [`crate::error::UgosError`] on failure.
pub async fn usage(
    client: &UgosClient,
    images: &[DockerImage],
) -> Result<HashMap<String, Vec<String>>> {
    if images.is_empty() {
        return Ok(HashMap::new());
    }
    let list: Vec<_> = images
        .iter()
        .map(|i| json!({"imageId": i.image_id, "imageRef": i.image_ref}))
        .collect();
    let answer: ResultWrapper<Option<Vec<ImageUse>>> = client
        .post("docker/image/QueryAllContaners", &json!({ "list": list }))
        .await?;
    Ok(answer
        .result
        .unwrap_or_default()
        .into_iter()
        .map(|u| (u.image_id, u.names))
        .collect())
}

/// One page of the local images, each with the containers that use it.
///
/// # Errors
///
/// Returns the appropriate [`crate::error::UgosError`] on failure.
pub async fn images(client: &UgosClient, page: u32, page_size: u32) -> Result<Vec<ImageView>> {
    let list = client
        .docker_image_list(page, page_size)
        .await?
        .result
        .unwrap_or_default();
    let mut used = usage(client, &list).await?;
    Ok(list
        .into_iter()
        .map(|image| {
            let used_by = used.remove(&image.image_id).unwrap_or_default();
            ImageView { image, used_by }
        })
        .collect())
}

/// Find the one local image that `wanted` names: a full or shortened ID,
/// with or without `sha256:`, or `name:tag`.
///
/// # Errors
///
/// Returns [`crate::error::UgosError::NotFound`] when nothing matches and
/// [`crate::error::UgosError::Refused`] when a shortened ID fits several.
pub fn find_image<'a>(images: &'a [DockerImage], wanted: &str) -> Result<&'a DockerImage> {
    let hex = wanted.strip_prefix("sha256:").unwrap_or(wanted);
    let by_id = !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit());
    let matches: Vec<&DockerImage> = images
        .iter()
        .filter(|i| {
            let id = i.image_id.strip_prefix("sha256:").unwrap_or(&i.image_id);
            (by_id && id.starts_with(hex))
                || i.image_ref == wanted
                || format!("{}:{}", i.image_name, i.image_version) == wanted
        })
        .collect();
    match matches.as_slice() {
        [one] => Ok(one),
        [] => Err(crate::error::UgosError::NotFound {
            kind: "image",
            name: wanted.to_owned(),
        }),
        several => refuse!(
            "'{wanted}' fits {} images; give more of the ID or name:tag",
            several.len()
        ),
    }
}

/// Delete one local image and check that it is gone.
///
/// The web UI deletes through `BatchDeleteImage` with ID, status, name and
/// version of each image. `DeleteImage` with only an ID answers success and
/// keeps the image, so it is not used.
///
/// # Errors
///
/// Returns the lookup errors of [`find_image`], the API error, or
/// [`crate::error::UgosError::OperationFailed`] when UGOS still lists the
/// image afterwards (usually because a container uses it).
pub async fn remove(client: &UgosClient, wanted: &str) -> Result<DockerImage> {
    let list = all(client).await?;
    let image = find_image(&list, wanted)?.clone();
    let _: serde_json::Value = client
        .post(
            "docker/image/BatchDeleteImage",
            &json!({"imageIds": [{
                "id": image.image_id,
                "status": image.status,
                "imageName": image.image_name,
                "imageVersion": image.image_version,
            }]}),
        )
        .await?;
    let after = all(client).await?;
    if after.iter().any(|i| {
        i.image_id == image.image_id
            && i.image_name == image.image_name
            && i.image_version == image.image_version
    }) {
        let used = usage(client, std::slice::from_ref(&image))
            .await?
            .remove(&image.image_id)
            .unwrap_or_default();
        let why = if used.is_empty() {
            String::new()
        } else {
            format!("; containers using it: {}", used.join(", "))
        };
        return Err(crate::error::UgosError::OperationFailed(format!(
            "UGOS kept {}:{}{why}",
            image.image_name, image.image_version
        )));
    }
    Ok(image)
}

async fn all(client: &UgosClient) -> Result<Vec<DockerImage>> {
    Ok(client
        .docker_image_list(1, 1000)
        .await?
        .result
        .unwrap_or_default())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::find_image;
    use crate::types::docker::DockerImage;

    fn img(id: &str, name: &str, version: &str) -> DockerImage {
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
    fn an_image_is_found_by_id_prefix_or_tag() {
        let list = [
            img("sha256:abc111", "quay.io/a", "1"),
            img("sha256:abd222", "b", "latest"),
        ];
        assert_eq!(find_image(&list, "abc").unwrap().image_name, "quay.io/a");
        assert_eq!(find_image(&list, "sha256:abd2").unwrap().image_name, "b");
        assert_eq!(
            find_image(&list, "quay.io/a:1").unwrap().image_id,
            "sha256:abc111"
        );
        assert!(
            find_image(&list, "ab").is_err(),
            "an ambiguous prefix was accepted"
        );
        assert!(find_image(&list, "fff").is_err());
        assert!(find_image(&list, "b:2").is_err());
    }
}
