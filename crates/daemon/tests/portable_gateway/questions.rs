//! A developer's questions through Find: the memories and the questions of the repository's search fixture, which asks
//! for each memory in other words, on the fixture daemon.

use std::sync::atomic::Ordering;

use portable_gateway::DEFAULT_SCAN_BOUND;

use super::Daemon;
use super::held::fixture;
use super::matching::{Asker, key, memories};

/// Each memory is one commit, in the set's order, and each question is one Find at the set's limit of 10. The bounds
/// on places are the counts that the ranking by every term of a question reaches on this set: a rule on terms that
/// puts fewer than 15 wanted memories among the first five, or fewer than 8 first, fails here. That ranking's scan is
/// served 870 rows, 36 a Find, and the bound on rows is a third of it.
#[tokio::test]
async fn a_developers_question_finds_its_memory_from_a_third_of_the_rows() {
    let (texts, questions) = fixture();
    assert_eq!((texts.len(), questions.len()), (60, 24));
    let daemon = Daemon::start().await;
    memories(&daemon, 0..texts.len(), 1, |index| texts[index].clone()).await;
    let asker = Asker::bound(&daemon, false, DEFAULT_SCAN_BOUND).await;

    let (mut first, mut among_five) = (0, 0);
    for (question, wanted) in &questions {
        let (answer, _) = asker.find(question, 10).await;
        assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
        let results = answer["results"].as_array().unwrap();
        let place = (results.iter()).position(|result| result["key"] == key(*wanted));
        first += usize::from(place == Some(0));
        among_five += usize::from(place.is_some_and(|place| place < 5));
    }
    let served = asker.rows.load(Ordering::Relaxed);
    println!("first {first}, among the first five {among_five}, rows served {served}");
    assert!(among_five >= 15, "{among_five} among the first five");
    assert!(first >= 8, "{first} first");
    assert!(served <= 12 * questions.len(), "{served} rows served");
}
