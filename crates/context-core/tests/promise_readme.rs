//! The README gives the promise that `docs/promises.md` quotes. `promises.json` names the test here as the rule of a check
//! of its own, and each file of `promise_readme_faults/` is a wrong edit of the README that the test has to refuse. The
//! test reads the two texts and no item of this crate.

/// The README holds both passages of the page, the sentence and the limits of the scan, wherever their lines break.
#[test]
fn the_readme_gives_the_promise_of_the_page() {
    let folded = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let readme = folded(include_str!("../../../README.md"));
    let page = include_str!("../../../docs/promises.md");
    for begins in [
        "- Text is redacted for the secrets ",
        "The scan knows the usual forms ",
    ] {
        let mut passages = page.split("\n\n").map(folded);
        let passage = passages.find(|passage| passage.starts_with(begins));
        let passage = passage.expect("the page holds the passage");
        assert!(
            readme.contains(passage.trim_start_matches("- ")),
            "{begins}"
        );
    }
}
