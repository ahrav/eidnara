// Outside seat h678 (attack, review). The seam of the portable contract's `capture` on the route of a contract host
// (harness `cli`; #2466, #2706, #2742) with the hold of an assistant's message until a pass has shown it, which stands
// wherever the user's own file lists a transient tool (#2073, widened by #2664). A contract host sends no pass.
// docs/portable-contract.md says of the user's list: "This is no part of the contract, and no request or answer of it
// names such a tool."
use super::*;
use crate::tests::transient_tests::listed;

#[tokio::test]
async fn h678_a_hosts_offer_of_an_assistants_part_where_the_users_file_lists_a_tool() {
    let mut rows = Vec::new();
    for list in [&[][..], &["vault"]] {
        for role in ["user", "assistant"] {
            let (handler, store, _dir, project) = handler_on_a_kernel().await;
            let mut binding = binding_of(&project, "cli", "ses");
            binding.config.transient_tools = listed(list);
            let host = Host::bind(&handler, 31, binding);
            let offered = host.offer("m1", role, STATED).await;
            let first = host.next().await;
            let second = host.next().await;
            let queued = held_texts(&store).len();
            let state = |work: &Value| work["state"].clone();
            println!(
                "list {list:?}, a part of {role}: offer {offered}; next {}, then {}; rows in the queue {queued}",
                state(&first),
                state(&second)
            );
            rows.push((list.first().copied(), role, state(&first), queued));
        }
    }
    for (listed, role, state, queued) in rows {
        assert_eq!(
            (state, queued),
            (json!("work"), 1),
            "list {listed:?}, {role}"
        );
    }
}
