//! Prompt guidance and tool-manifest selection with content-derived cache identities.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Whether a tool may mutate durable state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Pure,
    Mutating,
}

/// Tool manifest entry exposed to a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub execution_mode: ExecutionMode,
    pub schema: Value,
}

use super::{
    eidnara_memory_description, eidnara_memory_schema, eidnara_note_description,
    eidnara_note_schema, eidnara_search_description, eidnara_search_schema,
};

/// Diagnostic emitted when light assets are unavailable and full assets are used.
pub const LIGHT_FALLBACK_NOTICE: &str = "prompt_surface selected light, but built-in light assets are not available yet; using the byte-identical full guidance and tool descriptions until light assets ship.";

pub(crate) const GUIDANCE_FULL_PRIMARY: &str = include_str!("../assets/guidance_primary.txt");
pub(crate) const GUIDANCE_FULL_NO_REDUCE: &str = include_str!("../assets/guidance_no_reduce.txt");

pub(crate) const GUIDANCE_LIGHT_PRIMARY_TEXT: &str =
    include_str!("../assets/guidance_light_primary.txt");
pub(crate) const GUIDANCE_LIGHT_NO_REDUCE_TEXT: &str =
    include_str!("../assets/guidance_light_no_reduce.txt");

const GUIDANCE_LIGHT_PRIMARY: Option<&str> = Some(GUIDANCE_LIGHT_PRIMARY_TEXT);
const GUIDANCE_LIGHT_NO_REDUCE: Option<&str> = Some(GUIDANCE_LIGHT_NO_REDUCE_TEXT);
const TOOL_LIGHT_DESCRIPTIONS: Option<&[(&str, &str)]> = Some(&[
    (
        EIDNARA_REDUCE_TOOL,
        "Queue a tagged reduction request for asynchronous delivery.",
    ),
    (
        "eidnara_memory",
        "Maintain standalone durable project facts: write new knowledge, update changed facts, archive obsolete facts, and merge duplicates.",
    ),
    (
        "eidnara_search",
        "Before answering from memory, keyword-search this session's notes and compacted summaries; this Claude Code leg is literal or by words, not semantic.",
    ),
    (
        EIDNARA_NOTE_TOOL,
        "Save or inspect future session follow-ups; surface_condition is recorded but not evaluated on this Claude Code leg. In `<new-notes>` the characters `&`, `<` and `>` are shown as `&amp;`, `&lt;` and `&gt;`; write them plainly in an `update`.",
    ),
]);

/// Eidnara's reduce facade tool identifier, registered by Eidnara itself on every harness.
pub(crate) const EIDNARA_REDUCE_TOOL: &str = "eidnara_reduce";
/// Eidnara's note facade tool identifier, registered by Eidnara itself on every harness.
pub(crate) const EIDNARA_NOTE_TOOL: &str = "eidnara_note";

const EIDNARA_REDUCE_DESCRIPTION: &str =
    "Acknowledge a tagged reduction request for asynchronous delivery";

/// Tool IDs whose descriptions may be selected or overridden.
pub const PROMPT_SURFACE_TOOL_IDS: [&str; 4] = [
    EIDNARA_REDUCE_TOOL,
    "eidnara_memory",
    "eidnara_search",
    EIDNARA_NOTE_TOOL,
];

/// Authored prompt and description set selected for a session.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PromptSurfacePreset {
    #[default]
    Full,
    Light,
}

impl PromptSurfacePreset {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Light => "light",
        }
    }

    const NAMES: [&'static str; 2] = ["full", "light"];

    fn from_name<E: serde::de::Error>(name: &str) -> Result<Self, E> {
        match name {
            "full" => Ok(Self::Full),
            "light" => Ok(Self::Light),
            other => Err(E::unknown_variant(other, &Self::NAMES)),
        }
    }
}

/// The custom deserializer preserves serde's `"light"` and `{"light":null}` forms.
impl<'de> Deserialize<'de> for PromptSurfacePreset {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{Error, IgnoredAny, MapAccess, Visitor};

        struct Name(PromptSurfacePreset);

        impl<'de> Deserialize<'de> for Name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct NameVisitor;

                impl Visitor<'_> for NameVisitor {
                    type Value = Name;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                        formatter.write_str("`full` or `light`")
                    }

                    fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
                        PromptSurfacePreset::from_name(value).map(Name)
                    }
                }

                deserializer.deserialize_str(NameVisitor)
            }
        }

        struct PresetVisitor;

        impl<'de> Visitor<'de> for PresetVisitor {
            type Value = PromptSurfacePreset;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter
                    .write_str("`full` or `light`, as a string or as an object with a null value")
            }

            fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
                PromptSurfacePreset::from_name(value)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(Name(preset)) = map.next_key()? else {
                    return Err(A::Error::invalid_length(0, &self));
                };
                map.next_value::<()>()?;
                if map.next_key::<IgnoredAny>()?.is_some() {
                    return Err(A::Error::invalid_length(2, &self));
                }
                Ok(preset)
            }
        }

        deserializer.deserialize_any(PresetVisitor)
    }
}

/// Guidance shape selected according to availability of reduction support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidanceVariant {
    Full,
    NoReduce,
}

/// Selected static guidance and whether selection fell back to full guidance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidanceAsset {
    pub bytes: &'static str,
    pub fallback: bool,
}

/// The prompt-surface inputs that one reader of a session has frozen.
///
/// `tool_descriptions` keys are tool IDs. `BTreeMap` ordering makes derived identities independent of insertion order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptSurfaceSelection {
    pub model_key: Option<String>,
    pub config_identity: String,
    pub preset: PromptSurfacePreset,
    pub guidance_override: Option<String>,
    pub tool_descriptions: BTreeMap<String, String>,
}

impl Default for PromptSurfaceSelection {
    fn default() -> Self {
        Self {
            model_key: None,
            config_identity: String::new(),
            preset: PromptSurfacePreset::Full,
            guidance_override: None,
            tool_descriptions: BTreeMap::new(),
        }
    }
}

/// Selects authored guidance, using full bytes only when requested light bytes are absent.
pub fn guidance_asset(preset: PromptSurfacePreset, variant: GuidanceVariant) -> GuidanceAsset {
    let full = match variant {
        GuidanceVariant::Full => GUIDANCE_FULL_PRIMARY,
        GuidanceVariant::NoReduce => GUIDANCE_FULL_NO_REDUCE,
    };
    let light = match variant {
        GuidanceVariant::Full => GUIDANCE_LIGHT_PRIMARY,
        GuidanceVariant::NoReduce => GUIDANCE_LIGHT_NO_REDUCE,
    };

    match preset {
        PromptSurfacePreset::Full => GuidanceAsset {
            bytes: full,
            fallback: false,
        },
        PromptSurfacePreset::Light => GuidanceAsset {
            bytes: light.unwrap_or(full),
            fallback: light.is_none(),
        },
    }
}

/// The authored guidance for a route whose memory is off: that of [`guidance_asset`] less what it says of `eidnara_memory`, with no word that the other lacks. So a change of the one is a change of both.
pub fn memory_off_guidance(preset: PromptSurfacePreset, variant: GuidanceVariant) -> &'static str {
    use {GuidanceVariant as V, PromptSurfacePreset as P};
    match (preset, variant) {
        (P::Full, V::Full) => include_str!("../assets/guidance_primary_memory_off.txt"),
        (P::Full, V::NoReduce) => include_str!("../assets/guidance_no_reduce_memory_off.txt"),
        (P::Light, V::Full) => include_str!("../assets/guidance_light_primary_memory_off.txt"),
        (P::Light, V::NoReduce) => {
            include_str!("../assets/guidance_light_no_reduce_memory_off.txt")
        }
    }
}

/// What the guidance on `eidnara_reduce` says of summaries, in both presets. A model that believes it without them drops
/// output that nothing keeps.
const SUMMARY_PROMISES: [&str; 3] = [
    " As the session grows, earlier turns are automatically compacted into `<session-history>`.",
    " Eidnara preserves your full context across both compaction and restarts, so an upcoming restart or \"let's come back to this later\" is never a reason to take a note — nothing is lost either way.",
    "- ALL user messages and assistant conversation text — these are cheap and history_segmentalized automatically.\n",
];

/// A full window alone releases no marked output where no summary of the session stands: the plan of a pass asks for
/// a fold, and none is there. While a summary that Eidnara made of the session still stands, a full window releases.
const PRESSURE_PROMISE: &str = ", which stays fully visible until space is actually needed (as soon as the next turn if you're already under pressure, much later if not), so mark";
const LIGHT_QUEUE: &str = "QUEUES release rather than deleting immediately.";
const UNTIL_A_PAUSE: &str = "A marked output stays in your requests until the session has paused for longer than the provider's cache lifetime; the next request behind such a pause leaves it out. While a summary that Eidnara made of this session still stands, a full context window releases it too, as soon as the next request.";

/// `guidance` for a session that Eidnara does not summarize.
pub(crate) fn without_summaries(guidance: &str) -> String {
    (SUMMARY_PROMISES.iter())
        .fold(guidance.to_owned(), |text, said| text.replace(said, ""))
        .replace(PRESSURE_PROMISE, &format!(". {UNTIL_A_PAUSE} So mark"))
        .replace(LIGHT_QUEUE, &format!("{LIGHT_QUEUE} {UNTIL_A_PAUSE}"))
}

pub fn is_known_tool_id(tool_id: &str) -> bool {
    PROMPT_SURFACE_TOOL_IDS.contains(&tool_id)
}

pub fn warn_ignored_unknown_tool_description(tool_id: &str) {
    reportln!(
        "daemon: config warning: prompt_surface.tool_descriptions.{tool_id} is not a known eidnara_* tool ID; the override was ignored."
    );
}

pub fn tool_manifest_falls_back(preset: PromptSurfacePreset) -> bool {
    preset == PromptSurfacePreset::Light && TOOL_LIGHT_DESCRIPTIONS.is_none()
}

pub fn module_tools(selection: &PromptSurfaceSelection) -> Vec<Tool> {
    let description = |tool_id: &str, full: String| {
        selection
            .tool_descriptions
            .get(tool_id)
            .cloned()
            .or_else(|| {
                (selection.preset == PromptSurfacePreset::Light)
                    .then_some(TOOL_LIGHT_DESCRIPTIONS)
                    .flatten()
                    .and_then(|descriptions| {
                        descriptions
                            .iter()
                            .find_map(|(id, text)| (*id == tool_id).then(|| (*text).to_string()))
                    })
            })
            .unwrap_or(full)
    };

    vec![
        Tool {
            name: "transform".to_string(),
            description: Some(
                "Cache-stable context transform: folds compacted history into m0/m1 and applies frozen reductions".to_string(),
            ),
            execution_mode: ExecutionMode::Pure,
            schema: json!({ "type": "object" }),
        },
        Tool {
            name: EIDNARA_REDUCE_TOOL.to_string(),
            description: Some(description(
                EIDNARA_REDUCE_TOOL,
                EIDNARA_REDUCE_DESCRIPTION.to_string(),
            )),
            execution_mode: ExecutionMode::Pure,
            // `PromptSurfaceSelection` may replace only top-level tool descriptions.
            schema: json!({
                "type": "object",
                "properties": {
                    "drop": { "type": "string" }
                },
                "required": ["drop"],
                "additionalProperties": false
            }),
        },
        Tool {
            name: "eidnara_memory".to_string(),
            description: Some(description("eidnara_memory", eidnara_memory_description())),
            execution_mode: ExecutionMode::Mutating,
            schema: eidnara_memory_schema(),
        },
        Tool {
            name: "eidnara_search".to_string(),
            description: Some(description("eidnara_search", eidnara_search_description())),
            execution_mode: ExecutionMode::Pure,
            schema: eidnara_search_schema(),
        },
        Tool {
            name: EIDNARA_NOTE_TOOL.to_string(),
            description: Some(description(EIDNARA_NOTE_TOOL, eidnara_note_description())),
            execution_mode: ExecutionMode::Mutating,
            schema: eidnara_note_schema(),
        },
    ]
}

pub fn session_tools(selection: &PromptSurfaceSelection) -> Vec<Tool> {
    module_tools(selection)
        .into_iter()
        .filter(|tool| is_known_tool_id(&tool.name))
        .collect()
}

/// Returns configured identity verbatim, or hashes length-delimited selection fields.
pub fn selection_freeze_identity(selection: &PromptSurfaceSelection) -> String {
    if !selection.config_identity.is_empty() {
        return selection.config_identity.clone();
    }

    let mut hasher = Sha256::new();
    hash_part(&mut hasher, "preset", selection.preset.as_str());
    if let Some(guidance) = &selection.guidance_override {
        hash_part(&mut hasher, "guidance_override", guidance);
    }
    for (tool_id, description) in &selection.tool_descriptions {
        hash_part(&mut hasher, "tool", tool_id);
        hash_part(&mut hasher, "description", description);
    }
    format!("legacy{}", hex_digest(hasher.finalize()))
}

/// Derives a manifest epoch from preset and effective session-tool descriptions.
///
/// Legacy full selection with no overrides returns an empty epoch.
pub fn manifest_content_epoch(selection: &PromptSurfaceSelection) -> String {
    if selection.preset == PromptSurfacePreset::Full && selection.tool_descriptions.is_empty() {
        return String::new();
    }

    let mut hasher = Sha256::new();
    hash_part(&mut hasher, "preset", selection.preset.as_str());
    for tool in session_tools(selection) {
        hash_part(&mut hasher, "tool", &tool.name);
        hash_part(
            &mut hasher,
            "description",
            tool.description.as_deref().unwrap_or_default(),
        );
    }
    format!("pm{}", hex_digest(hasher.finalize()))
}

/// Hashes guidance bytes and domain-separates light preset content.
pub fn guidance_content_hash(text: &str, preset: PromptSurfacePreset) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    if preset == PromptSurfacePreset::Light {
        hasher.update(b"\n\0eidnara-prompt-surface:light");
    }
    hex_digest(hasher.finalize())
}

/// Combines guidance and non-legacy manifest identities into one prompt-surface epoch.
///
/// Legacy manifest selection returns an empty epoch regardless of guidance hash.
pub fn unified_content_epoch(
    system_prompt_hash: &str,
    selection: &PromptSurfaceSelection,
) -> String {
    let manifest_epoch = manifest_content_epoch(selection);
    if manifest_epoch.is_empty() {
        return String::new();
    }

    let mut hasher = Sha256::new();
    hash_part(&mut hasher, "guidance", system_prompt_hash);
    hash_part(&mut hasher, "manifest", &manifest_epoch);
    format!("ps{}", hex_digest(hasher.finalize()))
}

fn hash_part(hasher: &mut Sha256, label: &str, value: &str) {
    hasher.update(label.len().to_string().as_bytes());
    hasher.update(b":");
    hasher.update(label.as_bytes());
    hasher.update(b"=");
    hasher.update(value.len().to_string().as_bytes());
    hasher.update(b":");
    hasher.update(value.as_bytes());
    hasher.update(b";");
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    bytes
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The built-in guidance of each route, with memory on and off.
#[cfg(test)]
pub(crate) fn every_guidance() -> impl Iterator<Item = &'static str> {
    let presets = [PromptSurfacePreset::Full, PromptSurfacePreset::Light];
    presets.into_iter().flat_map(|preset| {
        [GuidanceVariant::Full, GuidanceVariant::NoReduce]
            .into_iter()
            .flat_map(move |variant| {
                [
                    guidance_asset(preset, variant).bytes,
                    memory_off_guidance(preset, variant),
                ]
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILT_IN_GUIDANCE: [&str; 4] = [
        GUIDANCE_FULL_PRIMARY,
        GUIDANCE_FULL_NO_REDUCE,
        GUIDANCE_LIGHT_PRIMARY_TEXT,
        GUIDANCE_LIGHT_NO_REDUCE_TEXT,
    ];

    /// The hand-written decode accepts exactly what the derive accepted: a variant name as a
    /// string or as the only key of an object whose value is `null`.
    #[test]
    fn preset_decodes_the_string_and_object_forms_and_refuses_the_rest() {
        let parse = |body: &str| serde_json::from_str::<PromptSurfacePreset>(body);
        assert_eq!(parse(r#""full""#).unwrap(), PromptSurfacePreset::Full);
        assert_eq!(
            parse(r#"{"light":null}"#).unwrap(),
            PromptSurfacePreset::Light
        );
        for refused in [
            r#""dark""#,
            r#"{"dark":null}"#,
            r#"{"light":1}"#,
            r#"{"light":null,"full":null}"#,
            r#"{}"#,
            "1",
            "null",
        ] {
            assert!(parse(refused).is_err(), "{refused}");
        }
        assert_eq!(
            serde_json::to_string(&PromptSurfacePreset::Light).unwrap(),
            r#""light""#
        );
    }

    /// `module_tools` and `TOOL_LIGHT_DESCRIPTIONS` re-spell the tool names
    /// that `PROMPT_SURFACE_TOOL_IDS` declares; a mismatch would silently drop
    /// a tool from the session manifest through the `is_known_tool_id` filter.
    /// The constant is a membership set, so order is not compared.
    #[test]
    fn session_tools_expose_exactly_the_declared_tool_ids() {
        let declared: std::collections::BTreeSet<&str> =
            PROMPT_SURFACE_TOOL_IDS.into_iter().collect();
        let names: std::collections::BTreeSet<String> =
            session_tools(&PromptSurfaceSelection::default())
                .into_iter()
                .map(|tool| tool.name)
                .collect();
        assert_eq!(
            names.iter().map(String::as_str).collect::<Vec<_>>(),
            declared.iter().copied().collect::<Vec<_>>()
        );
        let light_ids: std::collections::BTreeSet<&str> = TOOL_LIGHT_DESCRIPTIONS
            .expect("light descriptions are authored")
            .iter()
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(light_ids, declared);
    }

    #[test]
    fn light_slots_serve_authored_guidance_and_descriptions() {
        for variant in [GuidanceVariant::Full, GuidanceVariant::NoReduce] {
            let full = guidance_asset(PromptSurfacePreset::Full, variant);
            let light = guidance_asset(PromptSurfacePreset::Light, variant);
            assert_ne!(light.bytes.as_bytes(), full.bytes.as_bytes());
            assert!(!full.fallback);
            assert!(!light.fallback);
            assert_ne!(
                guidance_content_hash(full.bytes, PromptSurfacePreset::Full),
                guidance_content_hash(light.bytes, PromptSurfacePreset::Light)
            );
        }
        assert!(!tool_manifest_falls_back(PromptSurfacePreset::Light));
        assert!(!tool_manifest_falls_back(PromptSurfacePreset::Full));

        let full_tools = session_tools(&PromptSurfaceSelection::default());
        let light_tools = session_tools(&PromptSurfaceSelection {
            preset: PromptSurfacePreset::Light,
            ..PromptSurfaceSelection::default()
        });
        assert_eq!(light_tools.len(), full_tools.len());
        for (light, full) in light_tools.iter().zip(full_tools) {
            assert_eq!(light.name, full.name);
            assert_eq!(light.schema, full.schema);
            assert_eq!(light.execution_mode, full.execution_mode);
            assert_ne!(light.description, full.description);
        }
    }

    #[test]
    fn shared_guidance_names_one_memory_identity_form() {
        let memory_schema = eidnara_memory_schema();
        let memory_properties = memory_schema["properties"]
            .as_object()
            .expect("eidnara_memory schema has properties");
        assert!(memory_properties.contains_key("objectId"));
        assert!(memory_properties.contains_key("objectIds"));
        assert!(!memory_schema.to_string().contains("Claim"));
        assert!(!memory_properties.contains_key("mutationToken"));

        for guidance in BUILT_IN_GUIDANCE {
            assert!(guidance.contains("`objectId`/`objectIds`"));
            assert!(guidance.contains("`mem_<32hex>`"));
            assert!(
                !guidance.contains("Claim") && !guidance.contains("claim ID"),
                "{guidance}"
            );
            assert!(guidance.contains("`sources` permits only `memory`"));
            assert!(
                guidance.contains("when its current contract includes project memories")
                    || guidance.contains("when its contract includes project memories")
            );
            assert!(guidance.contains("notes or"));
            assert!(!guidance.contains("ctx_expand"));
            assert!(guidance.contains("`<session-history>`"));
        }
    }

    /// The guidance files' half: the plugins register the description, and the test of this name in
    /// `tool-registry.test.ts` holds it. The daemon's own manifest text of the tool stays as it was
    /// at the starting head, whole: there the answer alone says what serves a write.
    #[test]
    fn the_description_and_every_guidance_file_say_what_a_tool_write_is_served_for() {
        for guidance in BUILT_IN_GUIDANCE {
            assert!(
                guidance.lines().any(|line| line
                    == "Use `eidnara_memory` for durable project knowledge: create what future sessions must be able to find, and revise/archive/merge stale or duplicate memories of your own. Memories you create persist across sessions and are found with `eidnara_search`; where `eidnara_memory` has the argument `forProject`, set it for a fact of the project: one that you create without it in a session that has a name is kept for this user alone, no other user's search finds it, and this user's own may not. Each has no line of its own in `<project-memory>`, and the block of a new session holds what the user stated."),
                "{guidance}"
            );
            assert!(
                !guidance.contains("every new session starts with them"),
                "{guidance}"
            );
        }
        assert_eq!(
            eidnara_memory_description(),
            "Read and maintain durable project memories. Memories are addressed by object id (mem_<32hex>) taken from tool results; never use local row IDs. Create standalone facts, revise changed memories, archive them, and merge duplicates through the host commit path; revise and merge supersede their targets with one new object and return its id, and no token is passed."
        );
    }

    #[test]
    fn every_guidance_file_says_what_a_block_lines_id_may_be_used_for() {
        for guidance in BUILT_IN_GUIDANCE {
            assert!(
                guidance.lines().any(|line| line
                    .contains("names a valid `eidnara_memory` handle")
                    && line.contains(" use it directly for `get`. A line that states the user's own rule takes no `revise`, `archive` or `merge` from you: tell the user to state the new rule in a plain sentence or to run `/eidnara-memory-mark mark_stale` with that ID")),
                "{guidance}"
            );
        }
    }

    /// Every guidance asset names the marker shapes the renderer emits, in the grammar its one
    /// formatter writes, with the precedence sentence, and forbids reproducing them. The
    /// placeholder is `name` because `key = value` is text the secret scanner flags.
    #[test]
    fn every_guidance_names_the_correction_markers_the_renderer_emits() {
        use crate::decay_render::{MarkerForm, correction_marker, corrections_line};
        let shape = |value: &str, form: MarkerForm| {
            correction_marker(form, "name", value, 0).replace("@0", "@N")
        };
        let footer = corrections_line(&[
            shape("value", MarkerForm::Entry),
            shape("", MarkerForm::Entry),
        ]);
        for guidance in every_guidance() {
            let paragraph = guidance
                .lines()
                .find(|line| line.contains(&shape("value", MarkerForm::Splice)))
                .expect("a marker paragraph");
            assert!(
                paragraph.contains(&shape("", MarkerForm::Splice)),
                "{paragraph}"
            );
            assert!(paragraph.contains(&footer), "{paragraph}");
            assert!(paragraph.contains(crate::decay_render::PRECEDENCE_SENTENCE));
            let never = guidance
                .lines()
                .find(|line| line.contains("Never reproduce"))
                .expect("a never-reproduce line");
            for marker in [
                "`[corrected @N: …]`",
                "`[retracted @N: …]`",
                "`[corrections: …]`",
            ] {
                assert!(never.contains(marker), "{marker}: {never}");
            }
        }
    }

    /// Evaluator cassettes refuse any request the secret scanner flags, and every request
    /// carries one guidance asset, so no asset may hold secret-shaped text.
    #[test]
    fn no_guidance_holds_text_the_secret_scanner_flags() {
        let redactor = context_core::redaction::Redactor::new().unwrap();
        for guidance in every_guidance() {
            assert_eq!(redactor.redact(guidance).unwrap().detections, []);
        }
    }

    #[test]
    fn default_full_manifest_is_legacy_inert_and_overrides_only_descriptions() {
        let full = PromptSurfaceSelection::default();
        assert!(manifest_content_epoch(&full).is_empty());
        assert!(unified_content_epoch("guidance", &full).is_empty());

        let mut selected = full.clone();
        selected.preset = PromptSurfacePreset::Light;
        selected.tool_descriptions.insert(
            "eidnara_search".to_string(),
            "Replacement search prose.".to_string(),
        );
        let legacy = session_tools(&full);
        let tools = session_tools(&selected);
        assert_eq!(tools.len(), legacy.len());
        for (actual, expected) in tools.iter().zip(legacy) {
            assert_eq!(actual.name, expected.name);
            assert_eq!(actual.schema, expected.schema);
            assert_eq!(actual.execution_mode, expected.execution_mode);
        }
        assert_eq!(
            tools[2].description.as_deref(),
            Some("Replacement search prose.")
        );
        assert!(!manifest_content_epoch(&selected).is_empty());
        assert!(!unified_content_epoch("guidance", &selected).is_empty());
    }
}
