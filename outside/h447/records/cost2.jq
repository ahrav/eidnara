# One line a stage of the cost instrument (the final page): medians and ranges in milliseconds.
def med: sort | .[length/2|floor];
def ms: . / 10 | round / 100;
def span: "\(med|ms) (\(min|ms) to \(max|ms))";
def diff(a; b): (a) as $a | (b) as $b | [range(0; $a|length)] | map($a[.] - $b[.]);
"| \(.records) | \(.since) | \(.plain_us|span) | \(diff(.plain_again_us; .plain_us)|span) | \(diff(.listed_us; .plain_us)|span) | \(diff(.marked_us; .plain_us)|span) | \(.marked_made)\(if .marked_cut then ", cut" else "" end) | \(.find_words_us|span) | \(diff(.find_words_again_us; .find_words_us)|span) | \(.find_mark_us|span) | \(.find_since_words_us|span) | \(.find_mark_results) / \(.find_since_words_results) |"
