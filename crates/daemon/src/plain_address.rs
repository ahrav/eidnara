//! What a summary shows of a web address.

use std::sync::OnceLock;

use context_core::redaction::{
    MAX_REDACTABLE_BYTES, find_windowed_durable_text, redact_durable_text,
};
use regex::Regex;

/// A host, or a variable of a shell in its place, with a port or without one.
const ORIGIN: &str =
    r"(?:[a-z0-9._-]+|\[[0-9a-f:.]+\]|\$\w+|\$\{\w+\})(?::(?:[0-9]+|\$\w+|\$\{\w+\}))?";
const PATH: &str = r"/[a-z0-9/._~+-]*";
/// The signs that can stand behind an address and are none of it.
const CLOSING: &str = ")]}>|;,";
const QUOTES: [char; 3] = ['"', '\'', '`'];
/// What ends a word of a shell. It goes on behind any other blank, as a no-break space.
const BLANKS: [char; 3] = [' ', '\t', '\n'];

/// The scheme, the host, the port, and the path of `text`, the address of a page. The path ends at
/// the first sign that [`PATH`] does not name, since a query, a fragment and an address inside of an
/// address can be a key that the scan for secrets does not know. The scan reads the whole address, and
/// where it finds something in the part that is shown, the path is left out. A `…` stands behind an
/// address of whose path a part is not shown, which would else read as another page; a query and a
/// fragment that are left out have none. `None` for a text that
/// does not read as a web address, for one that is longer than a scan reads, and for one with an `@`: a
/// login can stand ahead of it, and be cut so that it reads as a host and a port.
pub(crate) fn plain_address(text: &str) -> Option<String> {
    static LOGIN: OnceLock<Regex> = OnceLock::new();
    static START: OnceLock<Regex> = OnceLock::new();
    if text.len() > MAX_REDACTABLE_BYTES {
        return None;
    }
    let text = text.trim();
    // An `@` as it is or as `%40`, also encoded again, as inside of another address.
    let login = LOGIN.get_or_init(|| pattern(&[r"[@\s]|%(?:25)*40"]));
    if login.is_match(text) {
        return None;
    }
    // Behind a host without a path stands a query, a fragment, or nothing.
    let parts = ["^(?i-u:(https?://", ORIGIN, ")(?:", PATH, "|[?#]|$))"];
    let start = START.get_or_init(|| pattern(&parts)).captures(text)?;
    let found = find_windowed_durable_text(text).ok()?;
    [start[0].trim_end_matches(['?', '#']), &start[1]]
        .into_iter()
        .find(|shown| {
            found.within(0..shown.len()).is_empty()
                && redact_durable_text(shown).detections.is_empty()
        })
        .map(|shown| {
            let rest = &text[shown.len()..];
            let is_whole = rest.is_empty() || rest.starts_with(['?', '#']);
            format!("{shown}{}", if is_whole { "" } else { "…" })
        })
}

fn pattern(parts: &[&str]) -> Regex {
    Regex::new(&parts.concat()).expect("a valid pattern")
}

/// Where the part of `text` ends that can be shown: behind the `://` of the first web address that is
/// not plain, or at the end of `text`. An address goes up to the next one of [`BLANKS`]. It is plain
/// where all of it is a host, a port, a path, and signs that close what stands ahead of it. A quote
/// right ahead of it has to close in it, and no other one stands ahead of it but around an address: a
/// shell goes on with the word behind a blank in quotes, so the rest of a key could stand behind the
/// address, and which quotes are open there is for a shell to say.
pub(crate) fn plain_end(text: &str) -> usize {
    static SCHEME: OnceLock<Regex> = OnceLock::new();
    static PLAIN: OnceLock<Regex> = OnceLock::new();
    let scheme = SCHEME.get_or_init(|| pattern(&["(?i)https?://"]));
    // A bracket or a brace can close the host or the port as well, so the pattern reads the closing signs.
    let plain = PLAIN.get_or_init(|| {
        let closing = regex::escape(CLOSING);
        pattern(&["^(?i-u:", ORIGIN, "(?:", PATH, ")?)[", &closing, "]*$"])
    });
    let mut at = 0;
    while let Some(scheme) = scheme.find_at(text, at) {
        let ahead = &text[at..scheme.start()];
        let behind = &text[scheme.end()..];
        let address = &behind[..behind.find(BLANKS).unwrap_or(behind.len())];
        let quote = ahead
            .chars()
            .next_back()
            .filter(|sign| QUOTES.contains(sign));
        let before = &ahead[..ahead.len() - quote.map_or(0, char::len_utf8)];
        let is_escaped = quote.is_some() && before.ends_with('\\');
        let inside = match quote {
            Some(quote) => address
                .split_once(quote)
                .filter(|(_, behind)| behind.chars().all(|sign| CLOSING.contains(sign)))
                .map(|(inside, _)| inside),
            None => Some(address),
        };
        let is_plain = !is_escaped
            && !before.contains(QUOTES)
            && inside.is_some_and(|inside| plain.is_match(inside));
        if !is_plain {
            return scheme.end();
        }
        at = scheme.end() + address.len();
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_shows_its_host_and_its_path_alone() {
        for (text, shown) in [
            ("https://h.dev/docs/page", "https://h.dev/docs/page"),
            (" https://h.dev ", "https://h.dev"),
            (
                "HTTP://[::1]:3000/a-b_c.d~e+f",
                "HTTP://[::1]:3000/a-b_c.d~e+f",
            ),
            (
                "https://h.dev:8443/a/b?page=2#top",
                "https://h.dev:8443/a/b",
            ),
            ("https://h.dev/release", "https://h.dev/release"),
            (
                "https://h.dev/release%20notes.pdf",
                "https://h.dev/release…",
            ),
            ("https://h.dev?sig=canary", "https://h.dev"),
            ("https://h.dev#canary", "https://h.dev"),
            ("https://h.dev/a.pdf?sig=canary", "https://h.dev/a.pdf"),
            ("https://h.dev/a#canary", "https://h.dev/a"),
            ("https://h.dev/a:canary", "https://h.dev/a…"),
            ("https://h.dev/a;session=canary", "https://h.dev/a…"),
            ("https://h.dev/a&sig=canary", "https://h.dev/a…"),
            ("https://h.dev/a=canary", "https://h.dev/a…"),
            ("https://h.dev/a%3Fsig%3Dcanary", "https://h.dev/a…"),
            ("https://h.dev/a%253Fsig%253Dcanary", "https://h.dev/a…"),
            (
                "https://h.dev/view/https://b.dev/canary",
                "https://h.dev/view/https…",
            ),
        ] {
            assert_eq!(plain_address(text).as_deref(), Some(shown), "{text}");
        }
        for text in [
            "",
            "h.dev/docs",
            "ftp://h.dev/a",
            "https://",
            "https:///a",
            "https://h.dev:/a",
            "https://h.dev;canary",
            "https://h.dev/a canary",
            "https://bob:canary/a",
            "https://bob:20%2Fcanary",
            "https://h.dev/view/https%3A%2F%2Fcanary%40b.dev",
            "https://h.dev/view/https%3A//canary%40b.dev/a",
            "https://h.dev/view/https:%2F%2Fcanary%40b.dev/a",
        ] {
            assert_eq!(plain_address(text), None, "{text}");
        }
        // Cut at a sign ahead of the `@`, each of the last four would read as a host and a port.
        for ahead in ["", "canary", "bob:20/", "bob:20#", "bob:20?", "bob:20;"] {
            for at in ["@", "%40", "%2540"] {
                let text = format!("https://{ahead}{at}h.dev/a");
                assert_eq!(plain_address(&text), None, "{text}");
            }
        }
    }

    #[test]
    fn a_page_shows_no_part_of_what_the_scan_finds() {
        let token = ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
        assert_eq!(plain_address(&format!("https://{token}/a")), None);
        let address = format!("https://h.dev/a/{token}?b");
        assert_eq!(plain_address(&address).as_deref(), Some("https://h.dev…"));
        // The scan knows this one by both of its parts, and the path ends between them.
        let parts = ["123456789012345", "%7C", "kQ7wZ2mN9xR4t", "V6bL1sD8fG3hJ"].concat();
        let address = format!("https://graph.facebook.com/{parts}");
        assert_eq!(
            plain_address(&address).as_deref(),
            Some("https://graph.facebook.com…")
        );
    }

    #[test]
    fn a_text_ends_at_an_address_that_holds_more_than_a_host_and_a_path() {
        for text in [
            "make test",
            "curl https://h.dev/docs/a-b_c.d~e+f -O",
            "curl HTTP://$HOST:$PORT/a http://${HOST}:8080 http://[::1]:3000/x && ls",
            "curl http://localhost:${PORT} http://${HOST} http://[::1] -O",
            r#"echo $(curl http://$HOST:${PORT}) [a](http://[::1]), "http://${HOST}""#,
            "echo $(curl https://h.dev) | tee a; open https://h.dev/a; ls",
            r#"curl "https://h.dev/a" 'http://h.dev' http://b.dev"#,
            r#"x=("https://h.dev/a");"#,
            "see [a](https://h.dev/a), <https://h.dev>, and `https://h.dev`",
        ] {
            assert_eq!(plain_end(text), text.len(), "{text}");
        }
        for sign in "?#@&;%\\:=!$*(\"'`é\u{a0}\r".chars() {
            let text = format!("curl HTTP://h.dev/a -O http://b.dev/a{sign}canary canary");
            let shown = "curl HTTP://h.dev/a -O http://";
            assert_eq!(&text[..plain_end(&text)], shown, "{text}");
        }
        for (text, shown) in [
            ("curl https:// canary", "curl https://"),
            ("curl https://h.dev: canary", "curl https://"),
            ("curl https://bob:canary", "curl https://"),
            ("curl https://$ canary", "curl https://"),
            // A blank in the quotes that stand right ahead of an address does not end the word.
            (r#"curl "https://h.dev ?sig=canary""#, r#"curl "https://"#),
            ("curl 'https://h.dev/a b?sig=canary'", "curl 'https://"),
            (r#"curl "https://h.dev/it' canary""#, r#"curl "https://"#),
            // A second quote opens the word again, and so does one behind an address without quotes.
            (
                r#"curl "https://h.dev/a"" ?sig=canary""#,
                r#"curl "https://"#,
            ),
            ("curl https://bob' canary'@h.dev", "curl https://"),
            ("curl https://bob:20' canary'@h.dev", "curl https://"),
            ("curl https://$(cat user):canary@h.dev", "curl https://"),
            // Another quote stands ahead of the address, open or not, or the one right ahead opens nothing.
            ("curl -H 'a: b' https://h.dev/a", "curl -H 'a: b' https://"),
            (
                r#"echo "'" ' https://bob:12 canary@h.dev'"#,
                r#"echo "'" ' https://"#,
            ),
            (
                r#"echo \"https://bob:12" canary@h.dev""#,
                r#"echo \"https://"#,
            ),
            (
                r#"curl -H "Referer: https://h.dev/a canary""#,
                r#"curl -H "Referer: https://"#,
            ),
            (
                r#"curl -H 'Referer: "https://h.dev/a" canary'"#,
                r#"curl -H 'Referer: "https://"#,
            ),
            ("echo `curl https://h.dev/a canary`", "echo `curl https://"),
            ("the page's https://h.dev/a canary", "the page's https://"),
        ] {
            assert_eq!(&text[..plain_end(text)], shown);
        }
    }
}
