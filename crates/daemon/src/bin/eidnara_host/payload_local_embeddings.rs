use host_runtime::local_embeddings::{LocalEmbeddingsComponent, LocalEmbeddingsLimits};

pub const BUNDLE_DIR: &str = "payload/model/gte-modernbert-base-f32";
pub const BUNDLE_MANIFEST: &str = "payload/model/gte-modernbert-base-f32/manifest.json";
pub const ORT_LIBRARY: &str = "payload/ort/libonnxruntime.so";

/// `files` lists each payload-relative path with its recorded sha256.
///
/// The component checks every staged file it loads against these digests when it opens the file: the ORT library
/// and the bundle `manifest.json` by their own sha256, and each bundle artifact by the sha256 that `manifest.json`
/// records, which must equal the artifact's entry here. A loader input added to this component takes its sha256
/// from `files` as well, because a warm demand checks only the generation's manifest.
pub fn component<'a>(
    root: &std::path::Path,
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> LocalEmbeddingsComponent {
    use host_runtime::local_embeddings::LocalEmbeddingsConfig;
    let mut ort = None;
    let mut bundle_manifest = None;
    let mut members = std::collections::BTreeMap::new();
    for (path, sha256) in files {
        match path {
            ORT_LIBRARY => ort = Some(sha256),
            BUNDLE_MANIFEST => bundle_manifest = Some(sha256),
            _ => {
                if let Some(name) = path
                    .strip_prefix(BUNDLE_DIR)
                    .and_then(|rest| rest.strip_prefix('/'))
                    .filter(|name| !name.contains('/'))
                {
                    members.insert(name.to_owned(), sha256.to_owned());
                }
            }
        }
    }
    let (Some(ort), Some(bundle_manifest)) = (ort, bundle_manifest) else {
        return LocalEmbeddingsComponent::new(None);
    };
    LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
        bundle_dir: root.join(BUNDLE_DIR),
        ort_library: root.join(ORT_LIBRARY),
        bundle_manifest_sha256: Some(bundle_manifest.to_owned()),
        bundle_member_sha256: Some(members),
        ort_library_sha256: ort.to_owned(),
        limits: LocalEmbeddingsLimits::shipped_lane(),
    }))
}
