//! A measured comparison of the outside seat h141, kept on its branch and landed by no ticket.
//!
//! The owner's source separates retrieval from retention: a source permits durable content, references only, or
//! transient use only. This module marks the third class at one door, a tool's result. A file beside the user's
//! configuration file, `transient-tools` with one tool name a line, names the tools whose results are for
//! transient use, where a product would read a user-only key of that configuration or a class on the wire block.
//! A marked result still goes to the model in the request it stands in. The daemon then keeps none of its bytes:
//! the tag row stores no source text, the summarizer and the stored transcript are shown the call, its status and
//! its size alone, and source capture publishes no unit for it.

use std::sync::OnceLock;

/// The file's name beside `eidnara.jsonc` of the user tier.
const MARK_FILE: &str = "transient-tools";

/// The tool names `list` holds: one a line, trimmed, empty lines left out.
fn parse(list: &str) -> Vec<String> {
    list.lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether the results of `tool_name` are for transient use. The file is read once, at the first question, so a
/// daemon that runs holds the list it started with.
pub(crate) fn is_transient_tool(tool_name: &str) -> bool {
    static TOOLS: OnceLock<Vec<String>> = OnceLock::new();
    TOOLS
        .get_or_init(|| {
            crate::config::user_config_base()
                .and_then(|base| std::fs::read_to_string(base.with_file_name(MARK_FILE)).ok())
                .map(|list| parse(&list))
                .unwrap_or_default()
        })
        .iter()
        .any(|name| name == tool_name)
}

#[cfg(test)]
mod tests {
    use super::parse;

    /// A reader that split at spaces or kept the line ends would mark no tool, or a tool of another name.
    #[test]
    fn the_file_names_one_whole_tool_a_line() {
        assert_eq!(
            parse("bash\n  read \r\n\nweb fetch\n"),
            ["bash", "read", "web fetch"]
        );
        assert!(parse(" \n\n").is_empty());
    }
}
