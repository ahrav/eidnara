//! The README gives the promise that `docs/promises.md` quotes. `promises.json` names the test here as the rule of a check
//! of its own, and each file of `promise_readme_faults/` is a wrong edit of the README that the test has to refuse. The
//! test reads the two texts and no item of this crate.

/// The README holds both passages of the page, the sentence and the limits of the scan, each to its end and wherever the
/// lines and paragraphs of the page break.
#[test]
fn the_readme_gives_the_promise_of_the_page() {
    let folded = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let readme = folded(include_str!("../../../README.md"));
    let promise = include_str!("../../../docs/promises.md")
        .split("\n- ")
        .skip(1)
        .map(folded)
        .find(|item| item.starts_with("Text is redacted for the secrets "))
        .expect("the page holds the promise");
    let limits = promise.find("The scan knows the usual forms ");
    let (sentence, limits) = promise.split_at(limits.expect("the page holds the limits"));
    for passage in [sentence.trim_end(), limits] {
        assert!(readme.contains(passage), "{passage}");
    }
}
