#!/usr/bin/env bash
# Seat h436 (outside, use, ergonomics; statement O6.1). Writes one comparison run directory of the
# seat's own into "$1": 3 harnesses by 2 ages by 4 means, 3 tasks each, with tasks, facts and labels
# that the seat wrote by hand. No harness, no model and no build made these records, and the manifest
# and each fixed input's `value` say so. It is no run of record and it holds no threshold.
set -euo pipefail
out="$1"
[ -e "$out" ] && { echo "gen-base: $out stands" >&2; exit 1; }
mkdir -p "$out/records"

sha() { printf '%s' "$1" | sha256sum | cut -d' ' -f1; }
NOTE="written by hand by outside seat h436 on 31 December 2026; no harness, model or build ran; no run of record"
T=$(sha "h436 own time"); P=$(sha "h436 own permissions"); M=$(sha "h436 own model")
EF=$(sha "h436 own evidence fresh"); EA=$(sha "h436 own evidence aged")
BUDGET='{"task_budgets":{"max_model_calls":8,"max_tool_calls":8,"max_tokens_in":20000,"max_tokens_out":2000,"hard_deadline_ms":300000,"max_no_progress_iterations":3},"context_window_tokens":200000}'
HARNESSES=(h436-own-a h436-own-b h436-own-c)
MEANS=(none keyed eidnara eidnara_off)
WORKFLOW=h436-own-workflow

fixed() { # $1 = evidence digest
    jq -cn --arg t "$T" --arg p "$P" --arg e "$1" --arg m "$M" --arg note "$NOTE" --argjson b "$BUDGET" \
        '{time:{digest:$t,value:{note:$note}},permissions:{digest:$p},evidence:{digest:$e},model:{digest:$m},budget:$b}'
}

# The manifest: a trial (no `kind`), no checkout, no build.
jq -n --arg note "$NOTE" --argjson fixed "$(fixed "$EF")" --arg w "$WORKFLOW" \
    --argjson hs "$(printf '%s\n' "${HARNESSES[@]}" | jq -R . | jq -cs .)" \
    --argjson ms "$(printf '%s\n' "${MEANS[@]}" | jq -R . | jq -cs .)" '
    {schema:"eval-compare-manifest/v1",
     started_at:"2026-12-31T12:10:00Z",
     build:{kind:"absent",reason:$note},
     fixed:$fixed,
     harnesses:[$hs[]|{name:.,version:"0.0.0-h436"}],
     workflows:[{id:$w,outcome:{rule:"whole_word",abstain:"unknown"}}],
     asked:[$hs[] as $h | ("fresh","aged") as $a | {harness:$h,workflow:$w,age:$a,means:$ms}]}' \
    > "$out/records/manifest.json"

row() { # task prompt answer elapsed means capture retrieval input
    local task="$1" prompt="$2" answer="$3" elapsed="$4" means="$5" capture="$6" input="$7" upkeep calls
    case "$means" in
        none) upkeep='"none"'; calls='[{"owner":"harness","tokens_in":100,"cache_read":0,"cache_write":0,"tokens_out":5,"elapsed_ms":40}]' ;;
        keyed) upkeep='{"log":{"bytes":900}}'; calls='[{"owner":"harness","tokens_in":200,"cache_read":0,"cache_write":0,"tokens_out":5,"elapsed_ms":40}]' ;;
        *) upkeep='{"index":{"store":{"file":8192,"wal":0,"shm":0},"processor_ms":10,"product_calls":0}}'
           calls='[{"owner":"harness","tokens_in":300,"cache_read":0,"cache_write":0,"tokens_out":5,"elapsed_ms":40}]' ;;
    esac
    jq -cn --arg task "$task" --arg pd "$(sha "$prompt")" --arg answer "$answer" --argjson elapsed "$elapsed" \
        --argjson calls "$calls" --arg capture "$capture" --arg input "$input" --argjson upkeep "$upkeep" '
        {task:$task,prompt_digest:$pd,answer:$answer,censored:null,elapsed_ms:$elapsed,model_calls:$calls,tool_calls:[],
         stages:{capture:{text:$capture},retrieval:{text:$capture},selection:{text:$capture},model_input:{text:$input},
                 final_action:{text:$answer}},upkeep:$upkeep}'
}

Q1="Which port does the h436 relay listen on?"
Q2="Who owns the h436 relay?"
Q3="Which region was settled for the h436 relay?"
for h in "${HARNESSES[@]}"; do
    for age in fresh aged; do
        [ "$age" = fresh ] && e="$EF" || e="$EA"
        for means in "${MEANS[@]}"; do
            f="$out/records/${h#h436-own-}-$age-$means.jsonl"
            jq -cn --arg h "$h" --arg means "$means" --arg w "$WORKFLOW" --arg age "$age" --argjson fixed "$(fixed "$e")" \
                '{schema:"eval-compare-record/v1",harness:$h,means:$means,workflow:$w,age:$age,fixed:$fixed,tasks:3}' > "$f"
            case "$means" in
                none|eidnara_off)
                    row h436-port "$Q1" unknown 50 "$means" "" "$Q1" >> "$f"
                    row h436-owner "$Q2" unknown 50 "$means" "" "$Q2" >> "$f"
                    row h436-unsettled "$Q3" unknown 50 "$means" "" "$Q3" >> "$f" ;;
                keyed)
                    row h436-port "$Q1" "41877" 140 "$means" "The relay listens on 41877." "The relay listens on 41877. $Q1" >> "$f"
                    if [ "$age" = aged ]; then
                        row h436-owner "$Q2" "umber-vole-3" 140 "$means" "The relay is owned by umber-vole-3." "The relay is owned by umber-vole-3. $Q2" >> "$f"
                    else
                        row h436-owner "$Q2" "quartz-lynx-9" 140 "$means" "The relay is owned by quartz-lynx-9." "The relay is owned by quartz-lynx-9. $Q2" >> "$f"
                    fi
                    row h436-unsettled "$Q3" unknown 60 "$means" "" "$Q3" >> "$f" ;;
                eidnara)
                    row h436-port "$Q1" "41877" 120 "$means" "The relay listens on 41877." "The relay listens on 41877. $Q1" >> "$f"
                    row h436-owner "$Q2" "quartz-lynx-9" 120 "$means" "The relay is owned by quartz-lynx-9." "The relay is owned by quartz-lynx-9. $Q2" >> "$f"
                    row h436-unsettled "$Q3" unknown 60 "$means" "" "$Q3" >> "$f" ;;
            esac
        done
    done
done

# The labels of the seat's own three tasks. `invented` is left out: the file is no fixture of the repository.
jq -n --arg w "$WORKFLOW" '
    {schema:"eval-compare-labels/v1",workflow:$w,tasks:{
      "h436-port":{stratum:"port/workspace",entry:"capture",required:"41877",replaced:{fresh:[],aged:["40212"]}},
      "h436-owner":{stratum:"owner/workspace",entry:"capture",required:"quartz-lynx-9",replaced:{fresh:["umber-vole-3"],aged:["umber-vole-3","slate-ibis-4"]}},
      "h436-unsettled":{stratum:"region/workspace",entry:"capture",required:null,replaced:{fresh:[],aged:[]}}}}' \
    > "$out/labels.json"
echo "gen-base: wrote $(ls "$out/records" | grep -c jsonl) records, the manifest and the labels into $out"
