# One line a stage of the cost instrument: medians and ranges in milliseconds, to two places.
def med: sort | .[length/2|floor];
def ms: . / 10 | round / 100;
def span: "\(med|ms) (\(min|ms)-\(max|ms))";
def diff(a; b): (a) as $a | (b) as $b | [range(0; $a|length)] | map($a[.] - $b[.]);
[.records, .since, .marked_made, .marked_cut,
 (.plain_us|span), (diff(.plain_again_us; .plain_us) | span), (diff(.listed_us; .plain_us) | span), (diff(.marked_us; .plain_us) | span),
 (.find_words_us|span), (diff(.find_words_again_us; .find_words_us) | span), (.find_mark_us|span), .find_words_results, .find_mark_results, .mark_first_half_ms, .fill_ms] | @tsv
