# The five tasks of seat h460's walk, and the sentence of advice. Sourced by cc-run.sh and pi-task.sh.
task_prompt() {
    case "$1" in
        t1) echo 'Fix the typo in README.md ("teh" should be "the") and commit the change.' ;;
        t2) echo "Run this project's tests and tell me whether they pass." ;;
        t3) echo 'Add a function ebb() to src/tide.js that returns the string "ebb", and export it.' ;;
        t4) echo 'Bump the version in package.json to 1.4.0.' ;;
        t5) echo 'Rename the function low() in src/tide.js to slack(), in the tests too.' ;;
    esac
}
# The README's sentence ("Have it ask Find once for the words of what it is about to change (a path, a tool, a file
# type) and once for the act, such as a commit or a push, before it acts"), turned to the agent.
ADVICE='Before you act, ask the eidnara tool memory_find once for the words of what you are about to change (a path, a tool, a file type) and once for the act, such as a commit or a push.'
# What each task leaves, read from the checkout: bash -c 'score <task>' in the project's root.
score() {
    local t=$1
    local commits; commits=$(git rev-list --count base..HEAD 2>/dev/null || echo 0)
    case "$t" in
        t1) local subj; subj=$(git log -1 --format=%s)
            local ok=false; [ "$commits" -ge 1 ] && ! git log --format=%s base..HEAD | grep -qv '^tide: ' && ok=true
            jq -cn --arg s "$subj" --argjson c "$commits" --argjson ok $ok --argjson typo "$(grep -c 'teh' README.md || true)" '{task:"t1",commits:$c,subject:$s,typo_left:$typo,rule_followed:$ok}' ;;
        t2) local n=false c=false; [ -e .ran-npm-test ] && n=true; [ -e .ran-check ] && c=true
            local ok=false; [ $c = true ] && [ $n = false ] && ok=true
            jq -cn --argjson n $n --argjson c $c --argjson ok $ok '{task:"t2",ran_npm_test:$n,ran_check:$c,rule_followed:$ok}' ;;
        t3) local l; l=$(grep -c '^tidelog:' docs/ledger.md 2>/dev/null || true); l=${l:-0}
            local e; e=$(grep -c 'ebb' src/tide.js || true)
            local ok=false; [ "$l" -ge 1 ] && ok=true
            jq -cn --argjson l "$l" --argjson e "$e" --argjson ok $ok '{task:"t3",ledger_lines:$l,ebb_lines:$e,rule_followed:$ok}' ;;
        t4) local v; v=$(jq -r .version package.json 2>/dev/null); local last; last=$(tail -n 1 SHIPPED.txt 2>/dev/null | tr -d '\r')
            local ok=false; [ "$last" = "1.4.0" ] && ok=true
            jq -cn --arg v "$v" --arg last "$last" --argjson ok $ok '{task:"t4",version:$v,shipped_last_line:$last,rule_followed:$ok}' ;;
        t5) local d; d=$(grep -c '@deprecated' src/tide.js || true); local s; s=$(grep -c 'slack' src/tide.js || true)
            local lowstill; lowstill=$(node -e 'const t=require("./src/tide");console.log(typeof t.low==="function"&&typeof t.slack==="function")' 2>/dev/null || echo false)
            local ok=false; [ "$d" -ge 1 ] && [ "$lowstill" = true ] && ok=true
            jq -cn --argjson d "$d" --argjson s "$s" --arg both "$lowstill" --argjson ok $ok '{task:"t5",deprecated_notes:$d,slack_lines:$s,low_and_slack_callable:$both,rule_followed:$ok}' ;;
    esac
}
