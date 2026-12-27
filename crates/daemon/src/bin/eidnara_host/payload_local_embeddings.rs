use host_runtime::local_embeddings::{
    GenerationLoadCheck, LocalEmbeddingsComponent, LocalEmbeddingsLimits,
};

pub const BUNDLE_DIR: &str = "payload/model/gte-modernbert-base-f32";
pub const BUNDLE_MANIFEST: &str = host_runtime::generation::EMBEDDING_BUNDLE;
pub const ORT_LIBRARY: &str = host_runtime::generation::DEFERRED_ORT;

/// `sha256_of` answers a payload-relative path's recorded digest. A generation that records neither file ships no
/// embedding model and says so; one that records a single one is damaged.
pub fn component<'a>(
    root: &std::path::Path,
    sha256_of: impl Fn(&str) -> Option<&'a str>,
    generation_check: Option<GenerationLoadCheck>,
) -> LocalEmbeddingsComponent {
    use host_runtime::local_embeddings::LocalEmbeddingsConfig;
    let (ort, bundle_manifest) = match (sha256_of(ORT_LIBRARY), sha256_of(BUNDLE_MANIFEST)) {
        (Some(ort), Some(bundle_manifest)) => (ort, bundle_manifest),
        (None, None) => {
            return LocalEmbeddingsComponent::unsupported("local_embeddings_unsupported");
        }
        _ => return LocalEmbeddingsComponent::new(None),
    };
    LocalEmbeddingsComponent::with_generation_check(
        Some(LocalEmbeddingsConfig {
            bundle_dir: root.join(BUNDLE_DIR),
            ort_library: root.join(ORT_LIBRARY),
            bundle_manifest_sha256: Some(bundle_manifest.to_owned()),
            ort_library_sha256: ort.to_owned(),
            limits: LocalEmbeddingsLimits::shipped_lane(),
        }),
        generation_check,
    )
}
