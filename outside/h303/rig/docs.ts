// Seat h303: a document that stands on the README's list `project_docs.files` (default ARCHITECTURE.md), and the file taken off the list.
// bun docs.ts <person> <phase>
//   shown : a new session; does its first request hold the document's sentence, and where?
//   off   : `"project_docs": {"files": []}` written into the user file (the README's wording).
//   gone  : the sentence taken out of the file itself (the file stays on the list).
// Each phase ends with a count of the made-up word in every file of the person (grep -a -o -c).
import { readFileSync, writeFileSync } from "node:fs";
import { homeOf, peerRecords, run, S, sleep } from "./lib";
import { open, repoOf } from "./sess";
const [person, phase, label] = process.argv.slice(2) as [string, string, string | undefined];
const WORD = "qvx44zed";
const say = (line: string): void => console.log(line);
if (phase === "shown") {
    const cell = `docs-${label ?? "1"}`;
    const s = await open(person, cell);
    await s.prompt("Hello.").catch(() => "");
    await s.prompt("What does the ledger do?").catch(() => "");
    await sleep(2500);
    const records = peerRecords(person, cell);
    const first = records.find((r) => r.caller === "conversation");
    const text = JSON.stringify(first?.body ?? first?.cut ?? {});
    const block = /<project-docs>[\s\S]*?<\/project-docs>/.exec(text)?.[0] ?? "";
    say(`session ${s.ref}`);
    say(`first request: ${first?.bytes} bytes; ${WORD} ${text.split(WORD).length - 1} times; a <project-docs> block: ${block ? "yes" : "no"}, with the word: ${block.includes(WORD) ? "yes" : "no"}`);
    if (block) say(`block head: ${block.slice(0, 420).replace(/\\n/g, " | ")}`);
    for (const caller of [...new Set(records.map((r) => r.caller))].filter((c) => c !== "conversation")) {
        const n = records.filter((r) => r.caller === caller && JSON.stringify(r.body ?? r.cut ?? {}).includes(WORD)).length;
        say(`calls of ${caller}: ${records.filter((r) => r.caller === caller).length}, with the word: ${n}`);
    }
    say(`told: ${s.told.filter((t) => !/^\[setStatus\]/.test(t)).join(" | ").slice(0, 500) || "-"}`);
    await s.quit();
} else if (phase === "off") {
    const file = `${homeOf(person)}/.config/eidnara/eidnara.jsonc`;
    const config = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
    config.project_docs = { files: [] };
    writeFileSync(file, `${JSON.stringify(config, null, 2)}\n`);
    say(`user file now: ${JSON.stringify(config)}`);
} else if (phase === "gone") {
    writeFileSync(`${repoOf(person)}/ARCHITECTURE.md`, "# Architecture\n\nNothing to see.\n");
    say("ARCHITECTURE.md rewritten without the sentence");
} else throw new Error(`no such phase: ${phase}`);
say(`-- ${WORD} on disk (files: lines that hold it):`);
say(run("bash", [`${S}/rig/wordgrep.sh`, person, WORD], { PATH: "/usr/bin:/bin" }, `${S}/rig`).out.trim() || "none");
process.exit(0);
