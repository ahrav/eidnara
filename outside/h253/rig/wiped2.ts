// Seat h253: everything that README "Removing what Eidnara stored" lists is deleted, the settings file is left (the README: "The settings are
// apart"), and a session from before is gone on with. bun wiped2.ts <person>. The session is outrule.ts's first one, with the rule zarquon79.
import { readFileSync, statSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";
const person = process.argv[2] as string;
const pi = person.startsWith("p");
const env = personEnv(person);
const home = homeOf(person);
const repo = `${home}/work/shop`;
const rec = `${S}/out/rec/${person}`;
let id = "";
const steps: Array<Record<string, unknown>> = [];
const note = (step: string, more: Record<string, unknown> = {}): void => { steps.push({ step, at: now(), ...more }); writeFileSync(`${S}/out/wiped2-${person}.json`, JSON.stringify({ person, steps }, null, 1)); };
const sh = (step: string, line: string): void => { const d = run("bash", ["-c", line], env, home, 200_000); note(step, { typed: line, exit: d.status, said: d.out.slice(0, 700) }); };
async function one(label: string, ref: string | undefined, line: string, word: string): Promise<string> {
    setCell(person, label);
    const s = pi ? await PiSession.open(repo, env, `${rec}/${label}.jsonl`, ref ? `--session ${ref}` : "") : await OcSession.open(repo, env, `${rec}/${label}.jsonl`, ref);
    const ref2 = s instanceof PiSession ? (((await s.rpc("get_state")) as { data?: { sessionFile?: string } }).data?.sessionFile ?? "") : s.id;
    await s.prompt(line);
    const caps = () => peerRecords(person, label).filter((r) => r.caller === "memory_capture");
    await waitFor(() => caps().some((r) => JSON.stringify(r.body ?? {}).includes(word)), 40_000, 500);
    await sleep(3000);
    const list = s instanceof PiSession ? (await s.command("/eidnara-memory-mark list")).join("\n") : await s.command("eidnara-memory-mark", "list");
    await s.quit();
    const conv = peerRecords(person, label).filter((r) => r.caller === "conversation");
    note(label, { typed: line, capturesThatHoldTheWord: caps().filter((r) => JSON.stringify(r.body ?? {}).includes(word)).length, extractorSaid: caps().map((r) => (r.reply?.text ?? "").slice(0, 500)), blockHoldsTheWord: /<project-memory>[\s\S]*<\/project-memory>/.exec((conv[0]?.body?.messages ?? []).flatMap((m) => (m.content ?? []).map((c) => String(c.text ?? ""))).join("\n"))?.[0]?.includes(word) ?? false, list: list.slice(0, 900) });
    return ref2;
}
note("the user file", { mtime: statSync(`${home}/.config/eidnara/eidnara.jsonc`).mtime.toISOString() });
id = await one("wiped2-rule", undefined, "In this project we always run the leak scan with the zarquon79 profile before a merge.", "zarquon79");
sh("eidnara daemon stop", "eidnara daemon stop");
sh("eidnara daemon status", "eidnara daemon status");
sh("the four places of the README's list, deleted", `rm -rf "$HOME/.local/share/eidnara" "$HOME/.local/share/search-families" "$HOME/.local/share/search-lifecycle" "$HOME/.local/share/.eidnara-coordination"; rm -rf "$TMPDIR"/eidnara-*; ls -A "$HOME/.local/share"`);
await one("wiped2-new", undefined, "Good day.", "zarquon79");
await one("wiped2-old", id, "One more step.", "zarquon79");
await one("wiped2-new2", undefined, "Good night.", "zarquon79");
console.log(`WIPED2-DONE ${person} ${now()}`);
process.exit(0);
