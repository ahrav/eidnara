#!/usr/bin/env bash
# case 12: ordinary shapes of a principal's name, a key and a field at the grant; and a field taken back by a newer hand-in
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case12"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c12-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'
QUIET=1
echo "--- principals: one gateway each, one refer"
i=0
while IFS= read -r pr; do
    i=$((i + 1)); gw_start "P$i"; gw_bind "P$i" "$WS" "$pr" "s-p$i" "$SRC" "$OPS"; b=$(printf '%s' "$ANS" | jq -c '.refusal // "bound"')
    refer "P$i" "docs/shape-$i" 1 1 '["tolverness handbook"]'; a=$(printf '%s' "$ANS" | jq -r '.outcome // .refusal')
    printf 'principal\t%s\t%s\t%s\n' "$pr" "$b" "$a" | tee -a "$W/shapes.tsv"; gw_stop "P$i"
done <<'PRINCIPALS'
alice@example.com
EXAMPLE\alice
550e8400-e29b-41d4-a716-446655440000
auth0|5f7c8ec7c33c6c004bbafe82
google-oauth2|103547991597142817347
9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08
user:12345
S-1-5-21-3623811015-3361044348-30300820-1013
PRINCIPALS
echo "--- keys and fields: one gateway, principal alice"
gw_start K; gw_bind K "$WS" alice s-k "$SRC" "$OPS"
n=0
while IFS= read -r key; do
    n=$((n + 1)); refer K "$key" 1 1 '["tolverness handbook"]'; printf 'key\t%s\t-\t%s\n' "$key" "$(printf '%s' "$ANS" | jq -r '.outcome // .refusal')" | tee -a "$W/shapes.tsv"
done <<'KEYS'
docs/plan-7
https://wiki.example.com/pages/viewpage.action?pageId=12345
s3://bucket/path/file.pdf
rec_8f14e45fceea167a5a36dedd4bea2543
550e8400-e29b-41d4-a716-446655440000
9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08
arn:aws:s3:::example-bucket/reports/q3.pdf
gid://shopify/Product/123
aGVsbG8gd29ybGQgdGhpcyBpcyBhIGtleQ==
https://files.example.com/d/1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgvE2upms/edit
KEYS
m=0
while IFS= read -r field; do
    m=$((m + 1)); refer K "field/$m" 1 1 "$(jq -cn --arg f "$field" '[$f]')"; printf 'field\t%s\t-\t%s\n' "$field" "$(printf '%s' "$ANS" | jq -r '.outcome // .refusal')" | tee -a "$W/shapes.tsv"
done <<'FIELDS'
Password policy 2027
API key rotation runbook
How to reset your password
Secrets management: overview
Token budget for the summarizer
Customer list (confidential)
FIELDS
unset QUIET
echo "--- a field that the host no longer permits: a newer hand-in takes its place"
refer K docs/reorg 1 1 '["tolverness handbook","wexcombe reorganisation"]'
find K wexcombe '["host_references"]'; row 12 "alice finds the record by the word of the field" "$NREF" "expected 1"
refer K docs/reorg 1 2 '["tolverness handbook"]'; row 12 "newer hand-in without the field, order 2: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find K wexcombe '["host_references"]'; row 12 "alice asks for the word of the field taken back" "$NREF" "expected 0"
refer K docs/reorg 1 2 '["tolverness handbook","wexcombe reorganisation"]'; row 12 "the first hand-in's fields sent again at order 2 (a late line): answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find K wexcombe '["host_references"]'; row 12 "alice behind the late line" "$NREF" "expected 0"
gw_stop K
cd "$XDG_DATA_HOME" && printf 'bytes of the taken-back field under the data root: %s\n' "$(grep -r --binary-files=text -o wexcombe . 2>/dev/null | wc -l)"
