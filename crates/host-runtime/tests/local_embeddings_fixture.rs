//! This test builds the `local_embeddings-tiny` bundle in memory and compares each artifact byte for byte with its
//! committed file in `tests/fixtures/local_embeddings-tiny/`.
//!
//! The model's two outputs make output selection observable: `last_hidden_state` gathers rows of the embedding
//! table stored in `embedding.bin` and is the certified output, and `token_embeddings` adds a fixed offset to it
//! as a dimension-compatible decoy. Each corpus vector is the mean of its text's token rows, L2-normalized as
//! FastEmbed normalizes. This file's `canonical_fingerprint` computes the manifest fingerprint as a separate
//! implementation of `host_runtime::local_embeddings::bundle::canonical_fingerprint` for this fixture's manifest
//! shape, an output selected by name and one external initializer, so the committed manifest is an oracle outside
//! the crate.
//!
//! `EIDNARA_REGENERATE_FIXTURES=1 cargo test --locked -p host-runtime --test local_embeddings_fixture` writes the
//! artifacts into the fixture directory, creating the directory when it is missing, and then runs the same
//! comparison. Regeneration stops before writing if the directory contains an unlisted entry. If regeneration
//! changes the manifest fingerprint, `the_committed_fixture_carries_its_canonical_fingerprint` fails its comparison
//! against the pinned literal; review the fixture diff and update that literal by hand only when the new digest is
//! intended.
//!
//! The fixture test checks bytes, and the ignored tests in `tests/local_embeddings_bundle.rs` check inference.
//! Inference reads `model.onnx`, `embedding.bin`, the tokenizer files, `corpus.json`, and the manifest's output,
//! pooling, and token limit. After changing any of them, regenerate the fixture and run the inference tests. They
//! load the regenerated bundle through the ONNX Runtime library that `EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY`
//! names. `certified_bundle_loads_and_serves_expected_vectors` requires a ready lane that serves the `corpus.json`
//! vectors within tolerance, and `wrong_but_dimension_compatible_output_fails_certification` and
//! `wrong_pooling_fails_certification` require the decoy output and CLS pooling to fail semantic certification.
//! The test binary compiles only with the `test-support` feature, and `--skip` leaves out the production test,
//! which also needs `EIDNARA_LOCAL_EMBEDDINGS_PRODUCTION_BUNDLE`:
//! `EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY=<ONNX Runtime library path> cargo test --locked -p host-runtime
//! --features test-support --test local_embeddings_bundle -- --ignored
//! --skip production_bundle_from_environment_certifies_offline`.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

const REGENERATE_ENV: &str = "EIDNARA_REGENERATE_FIXTURES";

const DIMS: usize = 8;
const MAX_TOKENS: usize = 8;
const PAD_TOKEN: &str = "[PAD]";
const UNK_TOKEN: &str = "[UNK]";
const WORDS: [&str; 10] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa",
];
const VOCAB_SIZE: usize = WORDS.len() + 2;

/// The embedding table as IEEE 754 single-precision bit patterns, one row per token id.
const TABLE_BITS: [[u32; DIMS]; VOCAB_SIZE] = [
    [
        0x3f779860, 0x3fccea4a, 0x3e5fbfa2, 0x3f9278b8, 0xbfb61ecc, 0x3dfe3fda, 0x3f778d30,
        0x3f6e7c95,
    ],
    [
        0x3cf49ae2, 0x401082a4, 0x3fbbf243, 0x3eeb78b8, 0x3f15f26a, 0x3f9e518c, 0x3f851322,
        0xbfe8b045,
    ],
    [
        0x3ff97160, 0xbfc933ce, 0xbf879f47, 0xbf123a0a, 0x3eff179c, 0xbff17738, 0x3e27c900,
        0x3ec034a9,
    ],
    [
        0x3e9ed1dc, 0xc00901e5, 0xbf8c284e, 0xbf0a42a7, 0xbf8729cd, 0x3e1a2f5f, 0xbf4512ce,
        0xbf9059d5,
    ],
    [
        0x3de0d8d9, 0xbf16dfe4, 0x3f875ee4, 0x3ec1ec07, 0x3d4a9825, 0xbe9a990e, 0xbf49b4aa,
        0x3d919544,
    ],
    [
        0x3f21497f, 0xbf9479f2, 0x3f121f78, 0x3fd7ae35, 0x3f89524f, 0xbd7ea0bb, 0x3fa22733,
        0x3f396c03,
    ],
    [
        0x3e834cf6, 0xbebbd7b1, 0x3f64cfab, 0x3f2d8a16, 0xbe896203, 0xc00ef4dd, 0x3f4371ab,
        0xbe462dd2,
    ],
    [
        0x401c0d5c, 0xbfc22b98, 0xbe76221a, 0xbeae3205, 0x3f6577fb, 0x3ef138be, 0xbf3e67ac,
        0xbdc402ce,
    ],
    [
        0x3fdd7219, 0xbf1a8beb, 0xbec618ea, 0xc0268160, 0x3e89220c, 0xbfacf5cc, 0xbf9de54c,
        0x3fb288fa,
    ],
    [
        0x40038be0, 0xbf6e83c9, 0xbf32fe5f, 0x3f4e93c1, 0x3f36bc53, 0xbf93467e, 0x3e61c3ae,
        0x3f1a5b01,
    ],
    [
        0x3f694999, 0xbe90e284, 0x3f97a10b, 0xbf5e3301, 0x3d8c035c, 0x3fb12bcf, 0x3e13b274,
        0x3f78054a,
    ],
    [
        0xbe0ddb18, 0xbfb223a0, 0xc00040ce, 0xbea72126, 0x3e09df00, 0x4000ab68, 0x3de4c739,
        0x3ec3c2d9,
    ],
];

/// `token_embeddings` has the shape of `last_hidden_state` and differs from it in every component by this offset.
const OFFSET: [f32; DIMS] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0];

/// The producer and graph names in `model.onnx`. Both enter the model digest and, through it, the fingerprint.
/// They spell the component `synapse`, unlike the `local_embeddings` name elsewhere, because changing either name
/// changes the committed model bytes, the model digest, and the fingerprint pinned in
/// `tests/local_embeddings_bundle.rs`. The producer and graph names are fixture-specific metadata.
const PRODUCER_NAME: &str = "synapse-tiny-generator";
const GRAPH_NAME: &str = "synapse_tiny";

const CORPUS_TEXTS: [&str; 6] = [
    "alpha beta gamma",
    "kappa iota theta eta",
    "alpha",
    "alpha beta gamma delta epsilon zeta eta theta",
    "alpha beta gamma delta epsilon zeta eta theta iota kappa",
    "unknownword alpha",
];

/// Field numbers and enum values of `onnx.proto`.
mod onnx {
    pub const MODEL_IR_VERSION: u32 = 1;
    pub const MODEL_PRODUCER_NAME: u32 = 2;
    pub const MODEL_GRAPH: u32 = 7;
    pub const MODEL_OPSET_IMPORT: u32 = 8;
    pub const OPSET_DOMAIN: u32 = 1;
    pub const OPSET_VERSION: u32 = 2;
    pub const GRAPH_NODE: u32 = 1;
    pub const GRAPH_NAME: u32 = 2;
    pub const GRAPH_INITIALIZER: u32 = 5;
    pub const GRAPH_INPUT: u32 = 11;
    pub const GRAPH_OUTPUT: u32 = 12;
    pub const NODE_INPUT: u32 = 1;
    pub const NODE_OUTPUT: u32 = 2;
    pub const NODE_OP_TYPE: u32 = 4;
    pub const NODE_ATTRIBUTE: u32 = 5;
    pub const ATTRIBUTE_NAME: u32 = 1;
    pub const ATTRIBUTE_I: u32 = 3;
    pub const ATTRIBUTE_TYPE: u32 = 20;
    pub const ATTRIBUTE_TYPE_INT: u64 = 2;
    pub const TENSOR_DIMS: u32 = 1;
    pub const TENSOR_DATA_TYPE: u32 = 2;
    pub const TENSOR_FLOAT_DATA: u32 = 4;
    pub const TENSOR_NAME: u32 = 8;
    pub const TENSOR_EXTERNAL_DATA: u32 = 13;
    pub const TENSOR_DATA_LOCATION: u32 = 14;
    pub const DATA_LOCATION_EXTERNAL: u64 = 1;
    pub const ENTRY_KEY: u32 = 1;
    pub const ENTRY_VALUE: u32 = 2;
    pub const VALUE_INFO_NAME: u32 = 1;
    pub const VALUE_INFO_TYPE: u32 = 2;
    pub const TYPE_TENSOR_TYPE: u32 = 1;
    pub const TENSOR_TYPE_ELEM_TYPE: u32 = 1;
    pub const TENSOR_TYPE_SHAPE: u32 = 2;
    pub const SHAPE_DIM: u32 = 1;
    pub const DIM_VALUE: u32 = 1;
    pub const DIM_PARAM: u32 = 2;
    pub const FLOAT: u64 = 1;
    pub const INT64: u64 = 7;
}

#[test]
fn the_committed_local_embeddings_tiny_bundle_is_the_generated_bundle() {
    let dir = fixture_dir();
    let artifacts = bundle();
    if std::env::var_os(REGENERATE_ENV).is_some_and(|value| value == "1") {
        write_artifacts(&dir, &artifacts).unwrap_or_else(|error| panic!("{error}"));
    }
    assert_dir_holds(&dir, &artifacts);
}

#[test]
fn regeneration_creates_a_missing_directory_and_refuses_an_unlisted_entry() {
    let artifacts = bundle();
    let root = tempfile::tempdir().expect("temp dir");

    let missing = root.path().join("absent").join("local_embeddings-tiny");
    write_artifacts(&missing, &artifacts).expect("regeneration creates a missing directory");
    assert_dir_holds(&missing, &artifacts);

    let partial = root.path().join("partial");
    std::fs::create_dir(&partial).expect("create partial dir");
    std::fs::write(partial.join("manifest.json"), b"stale manifest").expect("write stale manifest");
    write_artifacts(&partial, &artifacts).expect("regeneration fills a partial directory");
    assert_dir_holds(&partial, &artifacts);

    let stale = root.path().join("stale");
    std::fs::create_dir(&stale).expect("create stale dir");
    std::fs::write(stale.join("manifest.json"), b"stale manifest").expect("write stale manifest");
    std::fs::write(stale.join("extra.bin"), b"unlisted entry").expect("write unlisted entry");
    let error =
        write_artifacts(&stale, &artifacts).expect_err("an unlisted entry stops regeneration");
    assert!(
        error.contains("\"extra.bin\""),
        "the error names the unlisted entry: {error}"
    );
    assert_eq!(entry_names(&stale), ["extra.bin", "manifest.json"]);
    assert_eq!(
        std::fs::read(stale.join("manifest.json")).expect("read manifest"),
        b"stale manifest"
    );
    assert_eq!(
        std::fs::read(stale.join("extra.bin")).expect("read unlisted entry"),
        b"unlisted entry"
    );
}

#[test]
fn the_oracle_tokenizer_accepts_only_lowercase_ascii_words_and_spaces() {
    assert_eq!(tokenize("unknownword alpha"), [1, 2]);
    assert_eq!(
        tokenize("alpha beta gamma delta epsilon zeta eta theta iota kappa"),
        [2, 3, 4, 5, 6, 7, 8, 9]
    );
    for text in [
        "[PAD] alpha",
        "[UNK] alpha",
        "alpha,beta",
        "Alpha",
        "alpha\tbeta",
        "alpha\u{a0}beta",
    ] {
        assert!(
            std::panic::catch_unwind(|| tokenize(text)).is_err(),
            "the oracle refuses {text:?}"
        );
    }
}

#[test]
fn the_oracle_and_the_emitted_files_take_the_special_token_ids_from_the_emitted_vocabulary() {
    let artifacts = bundle();
    let parsed = |name: &str| -> Value {
        let (_, bytes) = artifacts
            .iter()
            .find(|(entry, _)| *entry == name)
            .unwrap_or_else(|| panic!("the bundle holds {name}"));
        serde_json::from_slice(bytes).unwrap_or_else(|error| panic!("parse {name}: {error}"))
    };
    let tokenizer = parsed("tokenizer.json");
    let emitted_id = |token: &str| {
        tokenizer["model"]["vocab"][token]
            .as_u64()
            .unwrap_or_else(|| panic!("tokenizer.json maps {token}"))
    };
    let unk = usize::try_from(emitted_id(UNK_TOKEN)).expect("the unknown id fits usize");
    assert_eq!(tokenize("unknownword"), [unk]);
    assert_eq!(
        parsed("config.json")["pad_token_id"].as_u64(),
        Some(emitted_id(PAD_TOKEN))
    );
}

#[test]
fn the_vocabulary_refuses_a_repeated_token() {
    assert_eq!(
        numbered_vocab(["[PAD]", "[UNK]", "alpha"]),
        [("[PAD]", 0), ("[UNK]", 1), ("alpha", 2)]
    );
    for tokens in [
        ["[PAD]", "[UNK]", "alpha", "alpha"],
        ["[PAD]", "[UNK]", "alpha", "[UNK]"],
    ] {
        assert!(
            std::panic::catch_unwind(|| numbered_vocab(tokens)).is_err(),
            "the vocabulary refuses {tokens:?}"
        );
    }
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/local_embeddings-tiny")
}

/// Writes every artifact into `dir`, creating `dir` when it is missing. An unlisted entry in `dir` stops the call
/// before any write, and the error names the entry.
fn write_artifacts(dir: &Path, artifacts: &[(&str, Vec<u8>)]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|error| format!("create {}: {error}", dir.display()))?;
    let unlisted: Vec<String> = entry_names(dir)
        .into_iter()
        .filter(|entry| artifacts.iter().all(|(name, _)| *name != entry.as_str()))
        .collect();
    if !unlisted.is_empty() {
        return Err(format!(
            "{} holds entries outside the generated artifacts: {unlisted:?}; remove them before regenerating",
            dir.display()
        ));
    }
    for (name, bytes) in artifacts {
        std::fs::write(dir.join(name), bytes).map_err(|error| format!("write {name}: {error}"))?;
    }
    Ok(())
}

/// `assert_dir_holds` performs a read-only check that the entry names and file contents of `dir` match `artifacts`
/// exactly.
fn assert_dir_holds(dir: &Path, artifacts: &[(&str, Vec<u8>)]) {
    let mut generated: Vec<&str> = artifacts.iter().map(|(name, _)| *name).collect();
    generated.sort_unstable();
    assert_eq!(
        entry_names(dir),
        generated,
        "the fixture directory holds exactly the generated artifacts"
    );
    for (name, bytes) in artifacts {
        let on_disk =
            std::fs::read(dir.join(name)).unwrap_or_else(|error| panic!("read {name}: {error}"));
        if let Some(offset) = first_difference(&on_disk, bytes) {
            panic!(
                "{name} differs from the generated bytes at offset {offset} \
                 (committed {} bytes, generated {} bytes); regenerate with \
                 {REGENERATE_ENV}=1 cargo test --locked -p host-runtime --test local_embeddings_fixture, \
                 and when an input that inference reads changes, also run the ONNX Runtime tests that \
                 the module doc of tests/local_embeddings_fixture.rs names",
                on_disk.len(),
                bytes.len()
            );
        }
    }
}

fn entry_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("list {}: {error}", dir.display()))
        .map(|entry| {
            let name = entry.expect("fixture entry").file_name();
            name.into_string().expect("fixture file names are UTF-8")
        })
        .collect();
    names.sort_unstable();
    names
}

fn first_difference(committed: &[u8], generated: &[u8]) -> Option<usize> {
    committed
        .iter()
        .zip(generated)
        .position(|(left, right)| left != right)
        .or_else(|| {
            (committed.len() != generated.len()).then_some(committed.len().min(generated.len()))
        })
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Every artifact of the bundle, named by its file in the fixture directory, in generation order.
fn bundle() -> Vec<(&'static str, Vec<u8>)> {
    let embedding: Vec<u8> = table()
        .iter()
        .flatten()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let model = model_onnx(embedding.len());
    let tokenizer = fixture_json(&json!({
        "version": "1.0",
        "truncation": null,
        "padding": null,
        "added_tokens": [],
        "normalizer": null,
        "pre_tokenizer": {"type": "Whitespace"},
        "post_processor": null,
        "decoder": null,
        "model": {
            "type": "WordLevel",
            "vocab": vocab()
                .into_iter()
                .map(|(token, id)| (token.to_owned(), Value::from(id)))
                .collect::<Map<String, Value>>(),
            "unk_token": UNK_TOKEN,
        },
    }));
    let config = fixture_json(&json!({
        "pad_token_id": token_id(PAD_TOKEN).expect("the vocabulary holds the pad token")
    }));
    let special_tokens_map = fixture_json(&json!({"pad_token": PAD_TOKEN, "unk_token": UNK_TOKEN}));
    let tokenizer_config =
        fixture_json(&json!({"model_max_length": MAX_TOKENS, "pad_token": PAD_TOKEN}));
    let items: Vec<Value> = CORPUS_TEXTS
        .iter()
        .map(|text| json!({"text": text, "expected": expected_vector(text).map(f64::from)}))
        .collect();
    let corpus = fixture_json(&json!({"tolerance": 1e-4, "items": items}));

    let artifact = |name: &str, bytes: &[u8]| json!({"name": name, "sha256": sha256_hex(bytes)});
    let mut manifest = json!({
        "schema_version": 1,
        "model": "tiny-test-model",
        "table_epoch": 1,
        "dims": DIMS,
        "pooling": "mean",
        "quantization": "none",
        "output": {"name": "last_hidden_state"},
        "max_tokens": MAX_TOKENS,
        "provenance": {"source": "local_embeddings-tiny test generator", "production": false},
        "recommended_batch": {"rows": 16, "token_budget": 8192},
        "model_file": artifact("model.onnx", &model),
        "external_initializers": [artifact("embedding.bin", &embedding)],
        "tokenizer": {
            "tokenizer": artifact("tokenizer.json", &tokenizer),
            "config": artifact("config.json", &config),
            "special_tokens_map": artifact("special_tokens_map.json", &special_tokens_map),
            "tokenizer_config": artifact("tokenizer_config.json", &tokenizer_config),
        },
        "corpus": artifact("corpus.json", &corpus),
    });
    manifest["fingerprint"] = Value::from(canonical_fingerprint(&manifest));
    let manifest = fixture_json(&manifest);

    vec![
        ("model.onnx", model),
        ("embedding.bin", embedding),
        ("tokenizer.json", tokenizer),
        ("config.json", config),
        ("special_tokens_map.json", special_tokens_map),
        ("tokenizer_config.json", tokenizer_config),
        ("corpus.json", corpus),
        ("manifest.json", manifest),
    ]
}

fn table() -> [[f32; DIMS]; VOCAB_SIZE] {
    TABLE_BITS.map(|row| row.map(f32::from_bits))
}

fn vocab() -> Vec<(&'static str, usize)> {
    numbered_vocab([PAD_TOKEN, UNK_TOKEN].into_iter().chain(WORDS))
}

/// `numbered_vocab` assigns each token its position as its id and panics on a repeated token, so `token_id` and
/// the token-to-id map in `tokenizer.json` agree on each token's id.
fn numbered_vocab(tokens: impl IntoIterator<Item = &'static str>) -> Vec<(&'static str, usize)> {
    let mut vocab: Vec<(&'static str, usize)> = Vec::new();
    for (token, id) in tokens.into_iter().zip(0..) {
        assert!(
            vocab.iter().all(|&(entry, _)| entry != token),
            "vocabulary token {token:?} repeats at id {id}"
        );
        vocab.push((token, id));
    }
    vocab
}

fn token_id(token: &str) -> Option<usize> {
    vocab()
        .into_iter()
        .find_map(|(entry, id)| (entry == token).then_some(id))
}

/// The oracle accepts lowercase ASCII words separated by spaces and returns at most `MAX_TOKENS` ids, mapping a word
/// outside the vocabulary to the id of `UNK_TOKEN`. It panics on any byte outside `a` to `z` and the ASCII space, so
/// a text containing `[PAD]` or `[UNK]` fails the assertion.
fn tokenize(text: &str) -> Vec<usize> {
    assert!(
        text.bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b' '),
        "corpus text {text:?} is outside the oracle's domain of lowercase ASCII words and spaces"
    );
    let unk = token_id(UNK_TOKEN).expect("the vocabulary holds the unknown token");
    text.split_ascii_whitespace()
        .take(MAX_TOKENS)
        .map(|word| token_id(word).unwrap_or(unk))
        .collect()
}

/// The corpus vectors follow numpy's float32 pooling and normalization order: `mean(axis=0)` adds the rows in
/// sequence and divides by the token count, and `sum()` adds the eight squares pairwise as
/// `((s0 + s1) + (s2 + s3)) + ((s4 + s5) + (s6 + s7))`. The divisor is the norm plus `1e-12`, added in float64
/// and rounded to float32.
fn expected_vector(text: &str) -> [f32; DIMS] {
    let ids = tokenize(text);
    assert!(
        !ids.is_empty(),
        "corpus texts must tokenize to at least one token"
    );
    let table = table();
    let mut sum = [0.0f32; DIMS];
    for &id in &ids {
        for (total, value) in sum.iter_mut().zip(table[id]) {
            *total += value;
        }
    }
    let count = ids.len() as f32;
    let pooled = sum.map(|total| total / count);
    // The array pattern enforces `DIMS == 8` at compile time.
    let [s0, s1, s2, s3, s4, s5, s6, s7] = pooled.map(|value| value * value);
    let squared_norm = ((s0 + s1) + (s2 + s3)) + ((s4 + s5) + (s6 + s7));
    let divisor = (f64::from(squared_norm.sqrt()) + 1e-12) as f32;
    pooled.map(|value| value / divisor)
}

/// The lane fingerprint: SHA-256 over a versioned, newline-joined `key=value` serialization of the fields that
/// determine the embedding space.
fn canonical_fingerprint(manifest: &Value) -> String {
    assert_eq!(
        manifest["output"].as_object().map(Map::len),
        Some(1),
        "the fixture manifest selects its output by name alone"
    );
    let output_name = manifest
        .pointer("/output/name")
        .and_then(Value::as_str)
        .expect("the fixture manifest names its output");
    let mut lines = vec![
        "eidnara-local-embeddings-fingerprint-v1".to_owned(),
        format!("model_file={}", field(manifest, "/model_file/sha256")),
    ];
    for initializer in manifest["external_initializers"]
        .as_array()
        .expect("external initializers")
    {
        let name = initializer["name"].as_str().expect("initializer name");
        let sha256 = initializer["sha256"].as_str().expect("initializer sha256");
        lines.push(format!(
            "external_initializer={}:{name}:{sha256}",
            name.len()
        ));
    }
    for (key, pointer) in [
        ("tokenizer", "/tokenizer/tokenizer/sha256"),
        ("config", "/tokenizer/config/sha256"),
        ("special_tokens_map", "/tokenizer/special_tokens_map/sha256"),
        ("tokenizer_config", "/tokenizer/tokenizer_config/sha256"),
        ("pooling", "/pooling"),
        ("quantization", "/quantization"),
    ] {
        lines.push(format!("{key}={}", field(manifest, pointer)));
    }
    lines.push(format!("output=name:{output_name}"));
    for (key, pointer) in [
        ("max_tokens", "/max_tokens"),
        ("dims", "/dims"),
        ("table_epoch", "/table_epoch"),
        ("corpus", "/corpus/sha256"),
    ] {
        lines.push(format!("{key}={}", field(manifest, pointer)));
    }
    sha256_hex(lines.join("\n").as_bytes())
}

/// Renders a pre-image value: a manifest string as itself, an unsigned integer in decimal.
fn field(manifest: &Value, pointer: &str) -> String {
    match manifest.pointer(pointer) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) if number.is_u64() => number.to_string(),
        other => panic!("manifest field {pointer} is {other:?}"),
    }
}

/// The ONNX model: `Gather(table, input_ids) -> last_hidden_state` and
/// `Add(last_hidden_state, offset) -> token_embeddings`, opset 13, IR version 8. The `table` initializer
/// references `embedding.bin` as external data of `table_len` bytes; the `offset` initializer holds its values.
/// When the graph changes, regenerate the fixture and run the ONNX Runtime tests listed in the module doc.
fn model_onnx(table_len: usize) -> Vec<u8> {
    let mut axis = Proto::default();
    axis.string(onnx::ATTRIBUTE_NAME, "axis")
        .int(onnx::ATTRIBUTE_I, 0)
        .int(onnx::ATTRIBUTE_TYPE, onnx::ATTRIBUTE_TYPE_INT);
    let gather = node(
        &["table", "input_ids"],
        &["last_hidden_state"],
        "Gather",
        &[axis],
    );
    let add = node(
        &["last_hidden_state", "offset"],
        &["token_embeddings"],
        "Add",
        &[],
    );

    let mut table = Proto::default();
    table
        .int(onnx::TENSOR_DIMS, VOCAB_SIZE as u64)
        .int(onnx::TENSOR_DIMS, DIMS as u64)
        .int(onnx::TENSOR_DATA_TYPE, onnx::FLOAT)
        .string(onnx::TENSOR_NAME, "table");
    let length = table_len.to_string();
    for (key, value) in [
        ("location", "embedding.bin"),
        ("offset", "0"),
        ("length", length.as_str()),
    ] {
        let mut entry = Proto::default();
        entry
            .string(onnx::ENTRY_KEY, key)
            .string(onnx::ENTRY_VALUE, value);
        table.message(onnx::TENSOR_EXTERNAL_DATA, &entry);
    }
    table.int(onnx::TENSOR_DATA_LOCATION, onnx::DATA_LOCATION_EXTERNAL);

    let offset_data: Vec<u8> = OFFSET
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let mut offset = Proto::default();
    offset
        .int(onnx::TENSOR_DIMS, DIMS as u64)
        .int(onnx::TENSOR_DATA_TYPE, onnx::FLOAT)
        .bytes(onnx::TENSOR_FLOAT_DATA, &offset_data)
        .string(onnx::TENSOR_NAME, "offset");

    let token_dims = [Dim::Param("batch"), Dim::Param("seq")];
    let hidden_dims = [
        Dim::Param("batch"),
        Dim::Param("seq"),
        Dim::Value(DIMS as u64),
    ];
    let mut graph = Proto::default();
    graph
        .message(onnx::GRAPH_NODE, &gather)
        .message(onnx::GRAPH_NODE, &add)
        .string(onnx::GRAPH_NAME, GRAPH_NAME)
        .message(onnx::GRAPH_INITIALIZER, &table)
        .message(onnx::GRAPH_INITIALIZER, &offset)
        .message(
            onnx::GRAPH_INPUT,
            &value_info("input_ids", onnx::INT64, &token_dims),
        )
        .message(
            onnx::GRAPH_INPUT,
            &value_info("attention_mask", onnx::INT64, &token_dims),
        )
        .message(
            onnx::GRAPH_OUTPUT,
            &value_info("last_hidden_state", onnx::FLOAT, &hidden_dims),
        )
        .message(
            onnx::GRAPH_OUTPUT,
            &value_info("token_embeddings", onnx::FLOAT, &hidden_dims),
        );

    let mut opset = Proto::default();
    opset
        .string(onnx::OPSET_DOMAIN, "")
        .int(onnx::OPSET_VERSION, 13);
    let mut model = Proto::default();
    model
        .int(onnx::MODEL_IR_VERSION, 8)
        .string(onnx::MODEL_PRODUCER_NAME, PRODUCER_NAME)
        .message(onnx::MODEL_GRAPH, &graph)
        .message(onnx::MODEL_OPSET_IMPORT, &opset);
    model.0
}

fn node(inputs: &[&str], outputs: &[&str], op_type: &str, attributes: &[Proto]) -> Proto {
    let mut node = Proto::default();
    for input in inputs {
        node.string(onnx::NODE_INPUT, input);
    }
    for output in outputs {
        node.string(onnx::NODE_OUTPUT, output);
    }
    node.string(onnx::NODE_OP_TYPE, op_type);
    for attribute in attributes {
        node.message(onnx::NODE_ATTRIBUTE, attribute);
    }
    node
}

enum Dim {
    Param(&'static str),
    Value(u64),
}

fn value_info(name: &str, elem_type: u64, dims: &[Dim]) -> Proto {
    let mut shape = Proto::default();
    for dim in dims {
        let mut entry = Proto::default();
        match dim {
            Dim::Param(param) => entry.string(onnx::DIM_PARAM, param),
            Dim::Value(value) => entry.int(onnx::DIM_VALUE, *value),
        };
        shape.message(onnx::SHAPE_DIM, &entry);
    }
    let mut tensor_type = Proto::default();
    tensor_type
        .int(onnx::TENSOR_TYPE_ELEM_TYPE, elem_type)
        .message(onnx::TENSOR_TYPE_SHAPE, &shape);
    let mut type_proto = Proto::default();
    type_proto.message(onnx::TYPE_TENSOR_TYPE, &tensor_type);
    let mut info = Proto::default();
    info.string(onnx::VALUE_INFO_NAME, name)
        .message(onnx::VALUE_INFO_TYPE, &type_proto);
    info
}

/// The encoder preserves call order, so callers determine the fixture bytes by writing fields in ascending
/// field-number order. A repeated scalar is one field per value; `float_data`, which `onnx.proto` declares
/// packed, is one length-delimited field holding every value.
#[derive(Default)]
struct Proto(Vec<u8>);

impl Proto {
    fn varint(&mut self, mut value: u64) {
        while value >= 0x80 {
            self.0.push((value & 0x7f) as u8 | 0x80);
            value >>= 7;
        }
        self.0.push(value as u8);
    }

    fn tag(&mut self, field: u32, wire_type: u64) {
        self.varint((u64::from(field) << 3) | wire_type);
    }

    fn int(&mut self, field: u32, value: u64) -> &mut Self {
        self.tag(field, 0);
        self.varint(value);
        self
    }

    fn bytes(&mut self, field: u32, value: &[u8]) -> &mut Self {
        self.tag(field, 2);
        self.varint(value.len() as u64);
        self.0.extend_from_slice(value);
        self
    }

    fn string(&mut self, field: u32, value: &str) -> &mut Self {
        self.bytes(field, value.as_bytes())
    }

    fn message(&mut self, field: u32, message: &Proto) -> &mut Self {
        self.bytes(field, &message.0)
    }
}

/// Serializes `value` in the layout of the committed fixture JSON: one space of indentation per level, object keys
/// in sorted order, and a trailing newline.
fn fixture_json(value: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_json(&mut out, value, 0);
    out.push('\n');
    out.into_bytes()
}

fn write_json(out: &mut String, value: &Value, level: usize) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) if number.is_f64() => {
            out.push_str(&fixture_float(number.as_f64().expect("float")));
        }
        Value::Number(number) => out.push_str(&number.to_string()),
        Value::String(text) => write_string(out, text),
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                newline(out, level + 1);
                write_json(out, item, level + 1);
            }
            newline(out, level);
            out.push(']');
        }
        Value::Object(map) if map.is_empty() => out.push_str("{}"),
        Value::Object(map) => {
            // Byte order of UTF-8 keys is code point order, the order Python's `sort_keys` uses.
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            entries.sort_unstable_by_key(|(key, _)| *key);
            out.push('{');
            for (index, (key, item)) in entries.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                newline(out, level + 1);
                write_string(out, key);
                out.push_str(": ");
                write_json(out, item, level + 1);
            }
            newline(out, level);
            out.push('}');
        }
    }
}

fn newline(out: &mut String, level: usize) {
    out.push('\n');
    out.push_str(&" ".repeat(level));
}

fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            ' '..='~' => out.push(c),
            _ => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }
    out.push('"');
}

fn fixture_float(value: f64) -> String {
    assert!(value.is_finite(), "JSON numbers are finite");
    let scientific = format!("{value:e}");
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("LowerExp writes an exponent");
    let exponent: i32 = exponent
        .parse()
        .expect("LowerExp writes an integer exponent");
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(magnitude) => ("-", magnitude),
        None => ("", mantissa),
    };
    if !(-4..16).contains(&exponent) {
        let exponent_sign = if exponent < 0 { '-' } else { '+' };
        return format!(
            "{sign}{mantissa}e{exponent_sign}{:02}",
            exponent.unsigned_abs()
        );
    }
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let integer_digits = exponent + 1;
    match usize::try_from(integer_digits) {
        Ok(0) | Err(_) => {
            let zeros = "0".repeat(integer_digits.unsigned_abs() as usize);
            format!("{sign}0.{zeros}{digits}")
        }
        Ok(point) if point < digits.len() => {
            format!("{sign}{}.{}", &digits[..point], &digits[point..])
        }
        Ok(point) => {
            let zeros = "0".repeat(point - digits.len());
            format!("{sign}{digits}{zeros}.0")
        }
    }
}
