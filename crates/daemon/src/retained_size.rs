//! This module estimates allocator-oriented retained sizes for memory-budgeted module holders.
//!
//! The estimates include inline collection elements, heap capacities, tree nodes, and `Arc` allocation headers.
//! Rust does not expose allocator size classes or `BTreeMap` node occupancy.
//! Cache admission and telemetry use the same routines, so their estimates cannot diverge.

use std::collections::{BTreeMap, HashMap};
use std::mem::size_of;

use memory_store::{
    BlockKind, HarnessMeta, MediaBlock, MessageOrigin, OpaqueBlock, OutputKind, ProviderExtras,
    ResultBlock, ResultBlockKind, ToolOutput, WireBlock, WireMessage,
};
use serde_json::Value;

/// Estimated strong and weak counters stored beside an `Arc` allocation.
pub(crate) const ARC_ALLOCATION_OVERHEAD_BYTES: usize = size_of::<usize>() * 2;
const BTREE_ENTRY_NODE_OVERHEAD_BYTES: usize = size_of::<usize>() * 3;

/// Estimates bytes retained by a cloned string, including its inline header.
pub(crate) fn cloned_string_retained_bytes(value: &str) -> usize {
    size_of::<String>().saturating_add(value.len())
}

/// Estimates `BTreeMap` allocation bytes for `len` entries.
///
/// The estimate charges each entry for inline key and value storage plus a
/// fixed three-word share of node metadata. Arithmetic saturates at `usize::MAX`.
pub(crate) fn btree_map_allocation_bytes<K, V>(len: usize) -> usize {
    len.saturating_mul(
        size_of::<K>()
            .saturating_add(size_of::<V>())
            .saturating_add(BTREE_ENTRY_NODE_OVERHEAD_BYTES),
    )
}

/// Estimates allocated hashbrown bucket bytes from admission capacity.
///
/// The estimate includes inline keys, inline values, and one control byte per
/// bucket. Arithmetic saturates at `usize::MAX`.
pub(crate) fn hash_map_allocation_bytes<K, V>(map: &HashMap<K, V>) -> usize {
    hash_map_bucket_bytes::<K, V>(hash_map_buckets(map.capacity()))
}

/// Estimates the hashbrown bucket bytes a map holds after admitting one more entry.
pub(crate) fn hash_map_allocation_bytes_after_insert<K, V>(map: &HashMap<K, V>) -> usize {
    if map.len() < map.capacity() {
        return hash_map_allocation_bytes(map);
    }
    let buckets = if map.capacity() == 0 {
        4
    } else {
        hash_map_buckets(map.capacity()).saturating_mul(2)
    };
    hash_map_bucket_bytes::<K, V>(buckets)
}

fn hash_map_buckets(capacity: usize) -> usize {
    // hashbrown uses one control byte per bucket and admits seven entries per eight buckets.
    // The calculation converts admission capacity to bucket count because `capacity()` reports admission capacity.
    capacity.saturating_mul(8).saturating_add(6) / 7
}

fn hash_map_bucket_bytes<K, V>(buckets: usize) -> usize {
    buckets.saturating_mul(
        size_of::<K>()
            .saturating_add(size_of::<V>())
            .saturating_add(1),
    )
}

/// Estimates total retained bytes for a JSON value, including its inline enum.
pub(crate) fn value_retained_bytes(value: &Value) -> usize {
    size_of::<Value>().saturating_add(value_heap_bytes(value))
}

/// Estimates heap bytes reachable from a JSON value.
///
/// String and vector branches charge capacity. Object branches charge entry
/// count because `serde_json::Map` does not expose tree-node capacity.
pub(crate) fn value_heap_bytes(value: &Value) -> usize {
    value_heap_bytes_by(value, |_, child| value_heap_bytes(child))
}

pub(crate) fn value_heap_bytes_by(
    value: &Value,
    mut child: impl FnMut(Option<&str>, &Value) -> usize,
) -> usize {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) => 0,
        Value::String(value) => value.capacity(),
        Value::Array(values) => values
            .capacity()
            .saturating_mul(size_of::<Value>())
            .saturating_add(values.iter().map(|value| child(None, value)).sum::<usize>()),
        Value::Object(values) => btree_map_allocation_bytes::<String, Value>(values.len())
            .saturating_add(
                values
                    .iter()
                    .map(|(key, value)| key.capacity().saturating_add(child(Some(key), value)))
                    .sum::<usize>(),
            ),
    }
}

/// As [`value_heap_bytes`], with every non-empty object charged at least one whole `BTreeMap`
/// leaf node, which a clone of the object allocates however few entries it holds.
pub(crate) fn value_heap_bytes_leaf_floored(value: &Value) -> usize {
    let heap = value_heap_bytes_by(value, |_, child| value_heap_bytes_leaf_floored(child));
    match value {
        Value::Object(fields) if !fields.is_empty() => heap.saturating_add(
            btree_leaf_node_bytes::<String, Value>()
                .saturating_sub(btree_map_allocation_bytes::<String, Value>(fields.len())),
        ),
        _ => heap,
    }
}

/// Entries one `BTreeMap` node holds at most: the standard library's `2 * B - 1` with `B = 6`.
const BTREE_NODE_CAPACITY: usize = 11;

/// The bytes of one `BTreeMap` leaf node: its parent pointer, its key and value arrays, and its
/// parent index and length, padded to `usize` alignment.
const fn btree_leaf_node_bytes<K, V>() -> usize {
    (size_of::<usize>()
        + BTREE_NODE_CAPACITY * (size_of::<K>() + size_of::<V>())
        + 2 * size_of::<u16>())
    .next_multiple_of(std::mem::align_of::<usize>())
}

/// Estimates heap bytes retained by provider namespaces, fields, and JSON values.
pub(crate) fn provider_extras_heap_bytes(extras: &ProviderExtras) -> usize {
    btree_map_allocation_bytes::<String, BTreeMap<String, Value>>(extras.len()).saturating_add(
        extras
            .iter()
            .map(|(namespace, fields)| {
                namespace
                    .capacity()
                    .saturating_add(btree_map_allocation_bytes::<String, Value>(fields.len()))
                    .saturating_add(
                        fields
                            .iter()
                            .map(|(key, value)| {
                                key.capacity().saturating_add(value_heap_bytes(value))
                            })
                            .sum::<usize>(),
                    )
            })
            .sum::<usize>(),
    )
}

fn optional_string_heap_bytes(value: Option<&String>) -> usize {
    value.map_or(0, String::capacity)
}

/// Estimates string-capacity bytes retained by optional message origin metadata.
pub(crate) fn origin_heap_bytes(origin: Option<&MessageOrigin>) -> usize {
    origin.map_or(0, |origin| {
        origin
            .provider
            .capacity()
            .saturating_add(origin.model.capacity())
            .saturating_add(origin.api.capacity())
    })
}

/// Estimates string-capacity bytes retained by harness metadata.
pub(crate) fn harness_meta_heap_bytes(meta: &HarnessMeta) -> usize {
    optional_string_heap_bytes(meta.harness_id.as_ref())
        .saturating_add(optional_string_heap_bytes(meta.finish.as_ref()))
}

fn opaque_block_heap_bytes(block: &OpaqueBlock) -> usize {
    value_heap_bytes(&block.source)
        .saturating_add(block.kind.capacity())
        .saturating_add(value_heap_bytes(&block.raw))
        .saturating_add(block.arc.as_ref().map_or(0, value_heap_bytes))
}

fn media_block_heap_bytes(block: &MediaBlock) -> usize {
    block
        .media_type
        .capacity()
        .saturating_add(optional_string_heap_bytes(block.filename.as_ref()))
        .saturating_add(value_heap_bytes(&block.source))
}

fn result_block_heap_bytes(block: &ResultBlock) -> usize {
    let kind_bytes = match &block.kind {
        ResultBlockKind::Text { text } => text.capacity(),
        ResultBlockKind::Media { media } => media_block_heap_bytes(media),
        ResultBlockKind::Opaque { opaque } => opaque_block_heap_bytes(opaque),
    };
    kind_bytes.saturating_add(provider_extras_heap_bytes(&block.provider_extras))
}

fn output_kind_heap_bytes(kind: &OutputKind) -> usize {
    match kind {
        OutputKind::Text { text } | OutputKind::ErrorText { text } => text.capacity(),
        OutputKind::Json { value } | OutputKind::ErrorJson { value } => value_heap_bytes(value),
        OutputKind::ExecutionDenied { reason } => optional_string_heap_bytes(reason.as_ref()),
        OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => blocks
            .capacity()
            .saturating_mul(size_of::<ResultBlock>())
            .saturating_add(blocks.iter().map(result_block_heap_bytes).sum::<usize>()),
    }
}

fn tool_output_heap_bytes(output: &ToolOutput) -> usize {
    output_kind_heap_bytes(&output.kind)
        .saturating_add(provider_extras_heap_bytes(&output.provider_extras))
}

fn kind_heap_bytes(kind: &BlockKind) -> usize {
    match kind {
        BlockKind::Text { text } | BlockKind::RedactedReasoning { data: text } => text.capacity(),
        BlockKind::Reasoning { text, signature } => text
            .capacity()
            .saturating_add(optional_string_heap_bytes(signature.as_ref())),
        BlockKind::ToolCall {
            id, name, input, ..
        } => id
            .capacity()
            .saturating_add(name.capacity())
            .saturating_add(value_heap_bytes(input)),
        BlockKind::ToolResult {
            id,
            tool_name,
            output,
            ..
        } => id
            .capacity()
            .saturating_add(tool_name.capacity())
            .saturating_add(tool_output_heap_bytes(output)),
        BlockKind::Media(media) => media_block_heap_bytes(media),
        BlockKind::Opaque(opaque) => opaque_block_heap_bytes(opaque),
    }
}

/// Estimates total bytes retained by one wire block.
pub(crate) fn wire_block_retained_bytes(block: &WireBlock) -> usize {
    let called_tools = size_of_val(&*block.called_tools)
        + (block.called_tools.iter().map(String::capacity)).sum::<usize>();
    let places = block.typed_answers.as_deref();
    let places = places.map_or(0, |held| {
        size_of_val(held) + 2 * size_of::<usize>() * held.capacity()
    });
    size_of::<WireBlock>()
        .saturating_add(kind_heap_bytes(block.kind()))
        .saturating_add(provider_extras_heap_bytes(&block.provider_extras))
        .saturating_add(called_tools)
        .saturating_add(places)
        .saturating_add(block.result_place().map_or(0, size_of_val))
}

/// Estimates total bytes retained by one wire message.
///
/// Block inline storage is charged through content capacity.
pub(crate) fn wire_message_retained_bytes(message: &WireMessage) -> usize {
    let blocks = message
        .content()
        .capacity()
        .saturating_mul(size_of::<WireBlock>())
        .saturating_add(
            message
                .content()
                .iter()
                .map(|block| {
                    wire_block_retained_bytes(block).saturating_sub(size_of::<WireBlock>())
                })
                .sum::<usize>(),
        );
    size_of::<WireMessage>()
        .saturating_add(message.role.capacity())
        .saturating_add(blocks)
        .saturating_add(origin_heap_bytes(message.origin.as_ref()))
        .saturating_add(provider_extras_heap_bytes(&message.provider_extras))
        .saturating_add(harness_meta_heap_bytes(&message.meta))
}

/// Charges one shared ingress shell's backing, including its Arc counters.
/// Each holder charges the whole allocation even when another holder shares it.
pub(crate) fn ingress_message_retained_bytes(message: &crate::wire::IngressMessage) -> usize {
    ARC_ALLOCATION_OVERHEAD_BYTES
        .saturating_add(size_of::<crate::wire::IngressMessage>())
        .saturating_add(message.mid.capacity())
        .saturating_add(
            wire_message_retained_bytes(&message.ck).saturating_sub(size_of::<WireMessage>()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use memory_store::HarnessMeta;

    fn text_message(blocks: Vec<WireBlock>) -> WireMessage {
        WireMessage::from_parts(
            "user",
            blocks,
            None,
            ProviderExtras::new(),
            HarnessMeta::default(),
        )
    }

    /// Decoding retains no envelope tree: a block or message decoded from JSON, with
    /// or without unknown envelope fields, charges the same bytes as one built from
    /// parts with equal typed fields.
    #[test]
    fn decoded_envelope_charges_only_typed_fields() {
        let bare = WireBlock::bare(BlockKind::Text {
            text: "a".repeat(16),
        });
        let mut json = serde_json::to_value(&bare).unwrap();
        json["future_field"] = Value::from("discarded on decode");
        let deserialized: WireBlock = serde_json::from_value(json).unwrap();
        assert_eq!(deserialized, bare);
        assert_eq!(
            wire_block_retained_bytes(&deserialized),
            wire_block_retained_bytes(&bare)
        );

        let constructed = text_message(vec![bare.clone()]);
        let mut json = serde_json::to_value(&constructed).unwrap();
        json["future_envelope"] = Value::from(1);
        let reparsed: WireMessage = serde_json::from_value(json).unwrap();
        assert_eq!(reparsed, constructed);
        assert_eq!(
            wire_message_retained_bytes(&reparsed),
            wire_message_retained_bytes(&constructed)
        );
    }

    /// The names stand in no byte of the wire and take no part in equality, so an estimate by the typed payload alone leaves them out. An edit of the payload keeps them.
    #[test]
    fn a_block_is_charged_for_the_tools_that_its_tool_called() {
        let text = || BlockKind::Text { text: "a".into() };
        let bare = WireBlock::bare(text());
        let mut block = bare.clone();
        let mut spare = String::with_capacity(40);
        spare.push_str("vault");
        let names = spare.capacity() + "ledger".len();
        assert!(names > "vaultledger".len());
        block.called_tools = [spare, "ledger".into()].into();
        *block.kind_mut() = text();
        assert_eq!(block, bare);
        let bare = wire_block_retained_bytes(&bare);
        let headers = 2 * size_of::<String>();
        assert_eq!(wire_block_retained_bytes(&block), bare + headers + names);
        block.given_file = Some(Box::new(0..1));
        let place = size_of::<std::ops::Range<usize>>();
        assert_eq!(
            wire_block_retained_bytes(&block),
            bare + headers + names + place
        );
        // The places of typed answers stand on no byte of the wire either: the list, and two words for each place that
        // it has room for, which is more than it holds.
        let mut held = Vec::with_capacity(8);
        held.extend([0..1, 2..3]);
        let room = held.capacity();
        block.typed_answers = Some(Box::new(held));
        let places = size_of::<Vec<std::ops::Range<usize>>>() + room * 2 * size_of::<usize>();
        assert!(room > 2);
        assert_eq!(
            wire_block_retained_bytes(&block),
            bare + headers + names + place + places
        );
    }

    #[test]
    fn message_accounting_charges_content_capacity_not_length() {
        let block = WireBlock::bare(BlockKind::Text { text: "a".into() });
        let mut exact = text_message(vec![block.clone()]);
        exact.content_mut().shrink_to_fit();
        let mut reserved = text_message(vec![block]);
        reserved.content_mut().reserve_exact(7);
        assert_eq!(exact.content().capacity(), 1);
        assert_eq!(reserved.content().capacity(), 8);

        assert_eq!(
            wire_message_retained_bytes(&reserved) - wire_message_retained_bytes(&exact),
            7 * size_of::<WireBlock>()
        );
    }
}
