//! A developer's questions through Find on the fixture daemon, over the repository's search fixture: each question asks
//! for one of the memories in other words, and the memories with no question compete as distractors.

use portable_gateway::DEFAULT_SCAN_BOUND;

use super::Daemon;
use super::held::fixture;
use super::matching::{Asker, key, memories};

/// Each memory is one commit, in the set's order, and each question is one Find at the set's limit of 10. The bounds
/// on places are the counts that the ranking by every term of a question reaches on this set: a rule on terms that
/// puts fewer than 15 wanted memories among the first five, or fewer than 8 first, fails here. That ranking's scan is
/// served 870 rows, 36 a Find, and the bound on rows is a third of it. The scan here is asked for whole pages, so it is
/// served each row that holds a term. The bound holds for this set's rows, one sentence and an
/// empty rationale each: a longer row holds more of the terms.
#[tokio::test]
async fn a_developers_question_finds_its_memory_from_a_third_of_the_rows() {
    let (texts, questions) = fixture();
    assert_eq!((texts.len(), questions.len()), (60, 24));
    let daemon = Daemon::start().await;
    memories(&daemon, 0..texts.len(), 1, |index| texts[index].clone()).await;
    let asker = Asker::bound(&daemon, false, DEFAULT_SCAN_BOUND).await;

    let (mut first, mut among_five, mut answered, mut served) = (0, 0, 0, 0);
    for (question, wanted) in &questions {
        let (answer, read) = asker.find(question, 10).await;
        assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
        let results = answer["results"].as_array().unwrap();
        let place = (results.iter()).position(|result| result["key"] == key(*wanted));
        first += usize::from(place == Some(0));
        among_five += usize::from(place.is_some_and(|place| place < 5));
        answered += results.len();
        served += read.rows;
    }
    println!("first {first}, among the first five {among_five}, rows served {served}");
    assert!(among_five >= 15, "{among_five} among the first five");
    assert!(first >= 8, "{first} first");
    // Each result is a row its scan was served: fewer rows than results means the seam did not count.
    let bound = answered..=12 * questions.len();
    assert!(bound.contains(&served), "{served} rows served");
}
