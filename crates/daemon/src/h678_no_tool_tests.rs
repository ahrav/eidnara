// Outside seat h678 (attack, review). The seam of #2746 (an OpenCode session without eidnara_reduce stores rows of its
// texts) with the list of transient tools (#2664, #2770, #2781): every standing test of the list asks with the tool
// present. These ask the same questions of a session whose plugin reports the tool absent.
use super::*;
use std::sync::atomic::Ordering;

/// The walk of `keep` without the agent's drop, which a session without the tool cannot ask for.
async fn walked(
    turn: &Turn,
    transient_tools: TransientTools,
) -> (BTreeSet<String>, Vec<memory_store::TagRow>, String) {
    let producer = Arc::new(ProducerState::default());
    let unlisted = keeping(TransientTools::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), unlisted).await;
    let root = project.to_str().unwrap();
    let mut bound = binding_with_harness(root, turn.harness, SESSION);
    bound.config = keeping(transient_tools);
    handler.bind_route(test_route(7), bound);
    activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
    (handler.memory_reviewer_status)
        .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
    copy_each_retained_publication(&dir.path().join("data"));

    let needles = turn.needles();
    let served = source_capture_tests::pass(&handler, turn.request(0, 1_000)).await;
    settled(&handler).await;
    let mut found = found_below(dir.path(), &needles);
    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let fired = source_capture_tests::pass(&handler, turn.request(40, 48_000)).await;
    println!("fired: {}", fired["history_summarizer"]);
    if fired["history_summarizer"]["fired"] == true {
        wait_for_count(&producer.starts, 1).await;
        wait_for_idle(&store).await;
    }
    settled(&handler).await;
    source_capture_tests::pass(&handler, turn.request(41, 48_000)).await;
    settled(&handler).await;
    found.extend(found_below(dir.path(), &needles));
    let tags = store.load_tags_for_session(SESSION).unwrap();
    (found, tags, served.to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn h678_a_listed_tools_result_in_opencode_without_the_tool() {
    for no_tool in [false, true] {
        H678_NO_TOOL.store(no_tool, Ordering::Relaxed);
        let turn = opencode_turn();
        let (found, tags, _) = walked(&turn, listed(&[VAULT, "mcp__made__*"])).await;
        println!("no_tool={no_tool} listed: found {found:#?}");
        for tag in &tags {
            println!(
                "  tag {} kind {} number {} bytes {:?}",
                tag.block_id,
                tag.kind,
                tag.tag_number,
                String::from_utf8_lossy(&tag.source_bytes)
                    .chars()
                    .take(60)
                    .collect::<String>()
            );
        }
        let (found, tags, _) = walked(&turn, TransientTools::default()).await;
        println!(
            "no_tool={no_tool} unlisted: {} places found, {} tags",
            found.len(),
            tags.len()
        );
    }
    H678_NO_TOOL.store(false, Ordering::Relaxed);
}
