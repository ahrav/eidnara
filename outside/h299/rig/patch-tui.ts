// Seat h299: tui.sh waits for a text on the screen before it types: bun patch-tui.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("tui.sh", "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 50)}`);
    t = t.replaceAll(from, to);
};
swap('enter() { $T send-keys -t t Enter; }', 'enter() { $T send-keys -t t Enter; }\n# waits until the screen holds the text, at most the given seconds\nseen() { for i in $(seq 1 $2); do $T capture-pane -p -t t | grep -q -- "$1" && return 0; sleep 1; done; echo "not seen in $2 s: $1"; return 1; }');
swap('keys "opencode -m $M"; enter; sleep 25; cap open\n  keys "We always keep the zqwalk rule zqt1 in mind."; enter; sleep 12; cap rule', 'keys "opencode -m $M"; enter; seen "Ask anything" 90; sleep 6; cap open\n  keys "We always keep the zqwalk rule zqt1 in mind."; sleep 1; enter; seen "Noted" 60; sleep 8; cap rule');
swap('keys "opencode -m $M"; enter; sleep 25; cap open-no-name\n  keys "We always keep the zqwalk rule zqt1 in mind."; enter; sleep 15; cap rule-no-name', 'keys "opencode -m $M"; enter; seen "Ask anything" 90; sleep 6; cap open-no-name\n  keys "We always keep the zqwalk rule zqt1 in mind."; sleep 1; enter; seen "Noted" 60; sleep 10; cap rule-no-name');
swap('keys "clear"; enter; keys "opencode -m $M -c"; enter; sleep 20; cap reopened-under-alice\n  keys "We always keep the zqwalk rule zqt2 in mind."; enter; sleep 15; cap rule-under-alice', 'keys "clear"; enter; sleep 1; keys "opencode -m $M -c"; enter; seen "zqt1" 90; sleep 8; cap reopened-under-alice\n  keys "We always keep the zqwalk rule zqt2 in mind."; sleep 1; enter; seen "zqt2 in mind" 30; sleep 12; cap rule-under-alice');
writeFileSync("tui.sh", t);
console.log("patched");
