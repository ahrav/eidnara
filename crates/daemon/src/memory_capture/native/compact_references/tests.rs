use super::*;

fn batch() -> (Vec<CaptureMessage>, Vec<ExistingCaptureMemory>) {
    let messages = vec![CaptureMessage {
        id: "source_1".into(),
        role: CaptureRole::User,
        text: "The export folder is gold. The reports stay green.".into(),
        own_id: true,
    }];
    let rows = [
        "The export folder is blue.",
        "The export folder is blue.",
        "The export folder is red.",
        "The reports stay green.",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, content)| ExistingCaptureMemory {
        id: format!("mem_{i:032x}"),
        category: "CONFIG_VALUES".into(),
        content: content.into(),
        can_replace: i != 3,
        source_revision: 7,
        created_commit_seq: 900,
        automatic: i != 2,
        contested: i == 1,
        current_work: i == 2,
        lead: None,
        stated_in: None,
    })
    .collect();
    (messages, rows)
}

fn offer(
    enabled: bool,
    messages: &[CaptureMessage],
    rows: &[ExistingCaptureMemory],
) -> (ReferenceIds, String) {
    let canonical = render_capture_prompt_with_existing(messages, rows).unwrap();
    let bytes = canonical.len();
    ReferenceIds::offer(enabled, messages, rows, canonical, bytes)
}

fn proposal(first: Value, second: Value) -> String {
    let mut a = json!({"category":"CONFIG_VALUES","content":"The new export folder","quote":"The export folder is gold.","speaker":"user","lifetime":"lasting"});
    let mut b = json!({"category":"CONFIG_VALUES","content":"The reports color","quote":"The reports stay green.","speaker":"user","lifetime":"lasting"});
    for (memory, links) in [(&mut a, first), (&mut b, second)] {
        memory
            .as_object_mut()
            .unwrap()
            .extend(links.as_object().unwrap().clone());
    }
    json!({"version":1,"decisions":[{"message_id":"source_1","memories":[a,b]}]}).to_string()
}

#[test]
fn compact_references_resolve_every_link_to_the_original_canonical_row() {
    let (mut messages, rows) = batch();
    messages.push(CaptureMessage {
        id: "source_2".into(),
        ..messages[0].clone()
    });
    let canonical = serde_json::to_value(&rows).unwrap();
    let (ids, compact) = offer(true, &messages, &rows);
    assert!(matches!(&ids, ReferenceIds::Ordinals(_)));
    assert!(compact.len() < offer(false, &messages, &rows).1.len());
    assert_eq!(compact, offer(true, &messages, &rows).1);
    let p: Value = serde_json::from_str(&compact).unwrap();
    assert_eq!(p["messages"], serde_json::to_value(&messages).unwrap());
    for (i, row) in rows.iter().enumerate() {
        let mut expected = canonical[i].clone();
        expected["id"] = json!(format!("m{}", i + 1));
        expected.as_object_mut().unwrap().remove("source_revision");
        expected
            .as_object_mut()
            .unwrap()
            .remove("created_commit_seq");
        assert_eq!(p["existing_memories"][i], expected);
        assert!(!compact.contains(&row.id));
    }
    let answer = proposal(
        json!({"replaces":"m1","also_replaces":["m2"],"contests":["m3"]}),
        json!({"duplicate_of":"m4"}),
    );
    // Both sources claim the same target; input order, not answer order, owns the first claim.
    let mut answer: Value = serde_json::from_str(&answer).unwrap();
    let decisions = answer["decisions"].as_array_mut().unwrap();
    let mut other = decisions[0].clone();
    other["message_id"] = json!("source_2");
    decisions.insert(0, other);
    let parsed = ids
        .parse(
            &answer.to_string(),
            &messages,
            &rows,
            &|_, _| true,
            &|_| Vec::new(),
            &|_| false,
        )
        .unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(
        parsed[1].as_ref().err(),
        Some(&"capture target is protected or already replaced")
    );
    let accepted = parsed.into_iter().next().unwrap().unwrap();
    assert_eq!(accepted.source_id, "source_1");
    let mem = accepted.memories;
    assert_eq!(mem[0].replaces.as_ref(), Some(&rows[0].id));
    assert_eq!(mem[0].also_replaces, [rows[1].id.clone()]);
    assert_eq!(mem[0].contests, [rows[2].id.clone()]);
    assert_eq!(mem[1].duplicate_of.as_ref(), Some(&rows[3].id));
    assert_eq!(serde_json::to_value(&rows).unwrap(), canonical);
    assert!(
        ids.parse(
            "{",
            &messages,
            &rows,
            &|_, _| true,
            &|_| Vec::new(),
            &|_| false
        )
        .is_err()
    );
    assert_eq!(serde_json::to_value(&rows).unwrap(), canonical);
}

/// A prompt for a contract host counts alike whatever the commits of its rows are, and one for a plugin as it is.
#[test]
fn a_hosts_prompt_counts_alike_for_each_commit() {
    let (messages, mut rows) = batch();
    let mut counted = |is_for_a_host: bool, commit: i64| {
        rows.iter_mut()
            .for_each(|row| row.created_commit_seq = commit);
        let prompt = render_capture_prompt_with_existing(&messages, &rows).unwrap();
        (
            prompt.len(),
            prompt.len() + untold_bytes(is_for_a_host, &rows),
        )
    };
    let (widest, all) = counted(true, i64::MAX);
    assert_eq!(widest, all);
    for commit in [0, 9, 10, 12_345] {
        assert_eq!(counted(true, commit).1, all, "{commit}");
        let (bytes, of_a_plugin) = counted(false, commit);
        assert_eq!(bytes, of_a_plugin, "{commit}");
    }
}

/// The gateway knows each prompt that this daemon writes: it hands those that tell no place in the store on as they are, and
/// takes the two members out of a canonical one. Rejects a member or a prompt that the daemon gains and the gateway does not.
#[test]
fn the_gateway_knows_each_prompt_of_the_daemon() {
    let (messages, rows) = batch();
    let text = "The export folder is gold.";
    for whole in [
        offer(true, &messages, &rows).1,
        super::super::super::reading::render_reading_prompt(text),
        super::super::super::reading::render_change_prompt(text, &rows),
    ] {
        assert_eq!(portable_gateway::for_a_host(whole.clone()), Some(whole));
    }
    let canonical = offer(false, &messages, &rows).1;
    let mut expected: Value = serde_json::from_str(&canonical).unwrap();
    for row in expected["existing_memories"].as_array_mut().unwrap() {
        for place in ["created_commit_seq", "source_revision"] {
            row.as_object_mut().unwrap().remove(place).unwrap();
        }
    }
    let handed_on = portable_gateway::for_a_host(canonical).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&handed_on).unwrap(), expected);
}

#[test]
fn only_the_answered_work_items_ordinals_are_available() {
    let (messages, first) = batch();
    let mut next = first[..2].to_vec();
    next.reverse();
    let (older, _) = offer(true, &messages, &first);
    let (later, _) = offer(true, &messages, &next);
    let answer = proposal(json!({"replaces":"m1"}), json!({}));
    let resolve = |ids: &ReferenceIds, rows: &[ExistingCaptureMemory]| {
        ids.parse(
            &answer,
            &messages,
            rows,
            &|_, _| true,
            &|_| Vec::new(),
            &|_| false,
        )
        .unwrap()
        .pop()
        .unwrap()
        .unwrap()
        .memories
        .remove(0)
        .replaces
        .unwrap()
    };
    // Preparing a second map did not overwrite the first one. The outer lease
    // check selects the work item before its proposal is parsed.
    assert_eq!(resolve(&older, &first), first[0].id);
    assert_eq!(resolve(&later, &next), first[1].id);
    for unoffered in ["m4", "m01", "1", first[0].id.as_str()] {
        let answer = proposal(
            json!({"replaces":unoffered,"also_replaces":["m2"],"contests":[unoffered]}),
            json!({"duplicate_of":unoffered}),
        );
        let mut decisions = later
            .parse(
                &answer,
                &messages,
                &next,
                &|_, _| true,
                &|_| Vec::new(),
                &|_| false,
            )
            .unwrap();
        let mem = decisions.pop().unwrap().unwrap().memories;
        assert!(
            mem[0].replaces.is_none()
                && mem[0].also_replaces.is_empty()
                && mem[0].contests.is_empty()
        );
        assert!(mem[1].duplicate_of.is_none());
        assert_eq!(mem[0].quote, "The export folder is gold.");
    }
}

#[test]
fn a_source_naming_an_offered_id_keeps_that_id_paired_with_its_content() {
    let (mut messages, mut rows) = batch();
    let named = "policy/\"archive\"";
    rows[2].id = named.into();
    let mut alternate = rows.clone();
    alternate[2].id.clone_from(&rows[0].id);
    alternate[0].id = named.into();
    messages.push(CaptureMessage {
        id: "source_2".into(),
        role: CaptureRole::User,
        text: format!("Keep the retention specified by {named}."),
        own_id: true,
    });
    for role in [CaptureRole::User, CaptureRole::Assistant] {
        messages[1].role = role;
        let mut prompts = Vec::new();
        for candidates in [&rows, &alternate] {
            let (mode, prompt) = offer(true, &messages, candidates);
            assert!(matches!(mode, ReferenceIds::Canonical));
            assert_eq!(
                prompt,
                render_capture_prompt_with_existing(&messages, candidates).unwrap()
            );
            prompts.push(prompt);
        }
        assert_ne!(prompts[0], prompts[1]);
    }
    messages[1].text = "Keep the retention specified by policy/\"other\".".into();
    let (mode, compact) = offer(true, &messages, &rows);
    assert!(matches!(mode, ReferenceIds::Ordinals(_)));
    assert_eq!(compact, offer(true, &messages, &alternate).1);
}

#[test]
fn names_in_the_source_or_offered_content_are_not_reassigned() {
    let (mut messages, mut rows) = batch();
    for role in [CaptureRole::User, CaptureRole::Assistant] {
        messages[0].role = role;
        messages[0].text = "The backup job on machine m1 finished.".into();
        let (ids, prompt) = offer(true, &messages, &rows);
        assert!(matches!(ids, ReferenceIds::Canonical));
        assert_eq!(
            prompt,
            render_capture_prompt_with_existing(&messages, &rows).unwrap()
        );
    }
    messages[0].text = "The backup job finished.".into();
    for mention in [
        "Use machine m2.".to_owned(),
        format!("See record {}.", rows[0].id),
    ] {
        rows[3].content = mention;
        let (ids, prompt) = offer(true, &messages, &rows);
        assert!(matches!(ids, ReferenceIds::Canonical));
        assert_eq!(
            prompt,
            render_capture_prompt_with_existing(&messages, &rows).unwrap()
        );
    }
}

#[test]
fn restored_ids_spend_serialized_bytes_and_leave_room_for_the_source_plan() {
    let (mut messages, mut rows) = batch();
    let original = render_capture_prompt_with_existing(&messages, &rows).unwrap();
    let limit = MAX_CAPTURE_OUTPUT_BYTES
        / (MAX_EXISTING_CANDIDATES + MAX_CAPTURE_MEMORIES * (1 + MAX_CONTESTS_PER_MEMORY));
    assert_eq!(serialized_id_limit(&messages, original.len()), limit);
    rows[2].id = "x".repeat(limit - 2); // The two string delimiters also take space.
    assert!(matches!(
        offer(true, &messages, &rows).0,
        ReferenceIds::Ordinals(_)
    ));
    rows[2].id.push('x');
    assert!(matches!(
        offer(true, &messages, &rows).0,
        ReferenceIds::Canonical
    ));
    rows[2].id = "\"".repeat(limit / 2 + 1);
    assert!(rows[2].id.len() < limit && serde_json::to_string(&rows[2].id).unwrap().len() > limit);
    let (mode, prompt) = offer(true, &messages, &rows);
    assert!(matches!(mode, ReferenceIds::Canonical));
    assert_eq!(
        prompt,
        render_capture_prompt_with_existing(&messages, &rows).unwrap()
    );
    assert!(prompt.len() < MAX_NATIVE_PROMPT_BYTES);

    rows[2].id = "short".into();
    messages[0].text = "A long source paragraph. ".repeat(200);
    assert!(matches!(
        offer(true, &messages, &rows).0,
        ReferenceIds::Ordinals(_)
    ));
    messages[0].text = "\"".repeat(5000);
    let (mode, prompt) = offer(true, &messages, &rows);
    assert!(prompt.len() < MAX_NATIVE_PROMPT_BYTES);
    assert_eq!(serialized_id_limit(&messages, prompt.len()), 0);
    assert!(matches!(mode, ReferenceIds::Canonical));
}

#[test]
fn an_interior_id_allowance_charges_the_snapshot_and_the_longest_encoded_quotation() {
    let (mut messages, template) = batch();
    messages[0].text = "x".repeat(1400);
    messages.push(CaptureMessage {
        id: "source_2".into(),
        text: "\"".repeat(1200),
        ..messages[0].clone()
    });
    let mut rows: Vec<_> = (0..32)
        .map(|i| ExistingCaptureMemory {
            id: format!("row_{i:02}"),
            content: "z".repeat(1800),
            ..template[0].clone()
        })
        .collect();
    // The second source costs 2,402 JSON bytes despite being shorter in raw bytes.
    // The 66,107-byte canonical prompt and 128 KiB frame leave 51 bytes per id.
    for (raw_len, compact) in [(49, true), (50, false)] {
        rows[0].id = "k".repeat(raw_len);
        let canonical = render_capture_prompt_with_existing(&messages, &rows).unwrap();
        assert!(canonical.len() < MAX_NATIVE_PROMPT_BYTES);
        assert_eq!(serialized_id_limit(&messages, canonical.len()), 51);
        let (mode, prompt) = offer(true, &messages, &rows);
        assert_eq!(matches!(mode, ReferenceIds::Ordinals(_)), compact);
        if !compact {
            assert_eq!(prompt, canonical);
        }
    }
}

#[test]
fn joining_sentences_restores_a_duplicate_target_the_extractor_never_named() {
    let sentences = [
        "Quick note before you go on: two export tasks are open and their order is undecided.",
        "One is a retry counter for the export client.",
        "The other is a dry-run flag for the export command.",
    ];
    let paragraph = sentences.join(" ");
    let (mut messages, template) = batch();
    messages[0].text = paragraph.clone();
    let target = |id: &str, text: &str| ExistingCaptureMemory {
        id: id.into(),
        content: format!("User stated: {text}"),
        category: "CONSTRAINTS".into(),
        ..template[0].clone()
    };
    let rows = [
        target("mem_first", sentences[0]),
        target("mem_whole", &paragraph),
    ];
    let (ids, _) = offer(true, &messages, &rows);
    assert!(matches!(ids, ReferenceIds::Ordinals(_)));
    let proposed:Vec<_>=sentences.iter().enumerate().map(|(i,s)|json!({"category":"CONSTRAINTS","content":format!("fact {i}"),"quote":s,"speaker":"user","duplicate_of":"m1"})).collect();
    let response = json!({"version":1,"decisions":[{"message_id":"source_1","memories":proposed}]});
    let source = ids
        .parse(
            &response.to_string(),
            &messages,
            &rows,
            &|_, _| true,
            &|_| Vec::new(),
            &|_| false,
        )
        .unwrap()
        .remove(0)
        .unwrap();
    assert_eq!(source.memories.len(), 3);
    for m in source.memories {
        assert_eq!(m.quote, paragraph);
        assert_eq!(m.duplicate_of.as_deref(), Some("mem_whole"));
    }
}

/// A statement reading can name one sentence of a joined quotation alone. The row that the extractor called it a repeat
/// of is asked for by its own id then, also where the joined quotation names another row that holds all of its words.
#[test]
fn each_part_of_a_joined_quotation_keeps_the_canonical_id_of_the_row_it_repeats() {
    let sentences = [
        "Quick note before you go on: two export tasks are open and their order is undecided.",
        "One is a retry counter for the export client.",
    ];
    let paragraph = sentences.join(" ");
    let (mut messages, template) = batch();
    messages[0].text = paragraph.clone();
    let [first, whole] = [
        ("mem_first", "Two tasks are open."),
        ("mem_whole", paragraph.as_str()),
    ]
    .map(|(id, text)| ExistingCaptureMemory {
        id: id.into(),
        content: format!("User stated: {text}"),
        category: "CONSTRAINTS".into(),
        ..template[0].clone()
    });
    for (rows, named) in [
        (vec![first.clone()], "mem_first"),
        (vec![first, whole], "mem_whole"),
    ] {
        let (ids, _) = offer(true, &messages, &rows);
        assert!(matches!(ids, ReferenceIds::Ordinals(_)));
        let proposed = sentences.map(|quote| {
            json!({"category": "CONSTRAINTS", "content": quote, "quote": quote,
                "speaker": "user", "duplicate_of": "m1"})
        });
        let decision = json!({"message_id": "source_1", "memories": proposed});
        let response = json!({"version": 1, "decisions": [decision]});
        let source = ids
            .parse(
                &response.to_string(),
                &messages,
                &rows,
                &|_, _| true,
                &|_| Vec::new(),
                &|_| false,
            )
            .unwrap()
            .remove(0)
            .unwrap();
        for memory in &source.memories {
            assert_eq!(memory.quote, paragraph);
            assert_eq!(memory.duplicate_of.as_deref(), Some(named));
        }
        let parts: Vec<_> = (source.repeated_parts.iter())
            .map(|part| (part.original.as_str(), part.target.as_str()))
            .collect();
        let expected = sentences.map(|quote| (quote.trim_end_matches('.'), "mem_first"));
        assert_eq!(parts, expected, "{named}");
    }
}

#[test]
fn disabled_empty_colliding_and_long_reference_sets_keep_the_original_request_bytes() {
    let (messages, mut rows) = batch();
    let same = |enabled: bool, rows: &[ExistingCaptureMemory]| {
        let original = render_capture_prompt_with_existing(&messages, rows).unwrap();
        let (mode, prompt) = offer(enabled, &messages, rows);
        assert!(matches!(mode, ReferenceIds::Canonical));
        assert_eq!(prompt, original);
    };
    same(false, &rows);
    same(true, &[]);
    let (mode, compact) = offer(true, &messages, &rows);
    assert!(matches!(mode, ReferenceIds::Ordinals(_)));
    for supplied in [compact, "{}".into()] {
        let bytes = supplied.len();
        let (mode, kept) = ReferenceIds::offer(true, &messages, &rows, supplied.clone(), bytes);
        assert!(matches!(mode, ReferenceIds::Canonical));
        assert_eq!(kept, supplied);
    }
    rows[2].id = "m1".into();
    same(true, &rows);
    rows[2].id = "long-key".repeat(128);
    same(true, &rows);
}

/// The portable contract states the bound of a prompt as the most that a piece of this build holds of `prompt`.
#[test]
fn the_portable_contract_states_the_bound_of_a_prompt() {
    let document = include_str!("../../../../../../docs/portable-contract.md");
    let document = document.split_whitespace().collect::<Vec<_>>().join(" ");
    let bound = MAX_NATIVE_PROMPT_BYTES;
    let stated = format!("{},{:03} bytes of `prompt`", bound / 1_000, bound % 1_000);
    assert!(document.contains(&stated), "{stated}");
}
