// Seat h299: what the three tellings in OpenCode's own terminal showed, in the filed requests: bun fix-requests6.ts
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 60)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
edit("/home/tsw/requests/OUTSIDE-explore-table-1.md", [
    [
        "| nothing | row yes; the word to the person was **not judged**: the rig has no terminal, and the refusal may be held for one |",
        "| nothing | yes: typed into OpenCode's own terminal in a tmux pane (01:47 UTC, `out-tui/tui1/01-open.txt`), the start shows a dialog `Eidnara configuration` with `The \"principal\" in <file> cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. The next OpenCode start leaves Eidnara off while the file holds it; restart OpenCode after fixing the file.` |",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-table-3.md", [
    [
        "Against the 40 lines of the reference: 34 are met as written.",
        "Against the 40 lines of the reference: 35 are met as written.",
    ],
    [
        " One was judged in Pi alone (line 18: whether a terminal of OpenCode is told that Eidnara is off for an unreadable name).",
        " Line 18 (Eidnara is off for an unreadable name and says so) was judged for OpenCode on its own terminal in a tmux pane, since the server's API shows no such word.",
    ],
    [
        "- OpenCode was driven over its server's API and Pi over its RPC mode: no screen was read. The wording a terminal shows for the refused session in OpenCode, and whether a terminal is told of an unreadable name, were not seen.",
        "- OpenCode was driven over its server's API and Pi over its RPC mode. A screen was read in three tellings alone, typed into OpenCode's own terminal in a tmux pane (`rig/tui.sh`, `out-tui/`, 01:47 to 01:50 UTC): the unreadable name, and the reopened session on the tip and on the prototype. Pi's terminal was not on a screen.",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-refused-for-the-folder.md", [
    [
        "The OpenCode notice was read from the server's event stream by a client that is no terminal, so it is the wording for \"a terminal that does not show the session\"; the wording for the session's own terminal is `foreignSessionNotice(\"start a new session\")` in the source and was not seen on a screen.",
        "In the runs the OpenCode notice was read from the server's event stream by a client that is no terminal, so it is the wording for \"a terminal that does not show the session\". The session's own terminal was read once behind them, typed in a tmux pane (01:47 to 01:50 UTC, `outside/h299/out-tui/tui2/04-rule-under-alice.txt`): a session with no name, the name `alice` set, `opencode -c`, a rule typed, and the toast reads `This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, start a new session.`; the stores hold no row of that rule.",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-name-prototype.md", [
    [
        "**The measured comparison.**",
        "On OpenCode's own terminal (typed in a tmux pane on the build of the second prototype, `outside/h299/out-tui/tui3/04-rule-under-alice.txt`, beside the tip's `tui2`), the toast of the reopened session reads `This session's memory was taken under another name than the one you have now, or under none (\"principal\" in your eidnara.jsonc), so its messages are not queued for new memory under this name. What was taken from it stays as it is. To save memory under this name, start a new session.` where the tip's reads `This session's memory belongs to another folder, ...`.\n\n**The measured comparison.**",
    ],
]);
const draft = "/home/tsw/research/outside/h299/result-draft.md";
edit(draft, [
    [
        "- OpenCode's terminal on a screen for the two cells this seat could not judge (the refusal's wording in the session's own terminal; whether a terminal is told that Eidnara is off for an unreadable name).\n",
        "",
    ],
    [
        "stories 1 to 13 twice a harness, 14 to 25 once; no screen was read; no clock was moved",
        "stories 1 to 13 twice a harness, 14 to 25 once; a screen was read in three tellings of OpenCode's terminal alone; no clock was moved",
    ],
]);
console.log("fixed");
