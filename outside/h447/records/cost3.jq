# Table 2a: the Finds alone, medians (ranges) in milliseconds, one row a stage.
def med: sort | .[length/2|floor];
def ms: . / 10 | round / 100;
def span: "\(med|ms) (\(min|ms) to \(max|ms))";
def diff(a; b): (a) as $a | (b) as $b | [range(0; $a|length)] | map($a[.] - $b[.]);
"| \(.records) | \(.since) | \(.find_mark_results)\(if .marked_cut then " of 100, cut" else "" end) | \(.find_mark_us|span) | \(.find_since_words_us|span) | \(.find_words_us|span) | \(diff(.find_words_again_us; .find_words_us)|span) |"
