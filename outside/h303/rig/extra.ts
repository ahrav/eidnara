// Seat h303: the probes at the edges, on the third pair of persons. bun extra.ts <person> <probe>
// reopen: the session whose messages a drop took is opened again and typed in; does capture make a memory of what the drop took?
// clidelete: `opencode session delete <id>` at a shell, with the daemon up; what Eidnara's store keeps of the session.
// downdelete: a session deleted in OpenCode while the daemon is stopped, and OpenCode closed with no later turn.
// turn: one turn in a new session (the "later turn" of the README).
// named: a Pi session that names a file and has the agent read it, and a note of the agent's.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { MODEL, OcSession, PiSession, homeOf, now, peerRecords, personEnv, run, S, setCell, sleep } from "./lib";
import { open, repoOf, scan } from "./sess";

const [person, probe, arg] = process.argv.slice(2) as [string, string, string | undefined];
const env = personEnv(person);
const repo = repoOf(person);
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const talk = JSON.parse(readFileSync(`${S}/out/talk-${person}.json`, "utf8")) as { sessions: Record<string, { id: string; ref: string }> };
const out: Record<string, unknown> = { person, probe, began: new Date().toISOString(), acts: [] as unknown[] };
const acts = out.acts as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/extra-${person}-${probe}${arg ? `-${arg}` : ""}.json`, JSON.stringify(out, null, 1));
const act = (what: string, typed: string, said: string, extra: Record<string, unknown> = {}): void => {
    acts.push({ at: now(), what, typed, said: said.length > 6000 ? `${said.slice(0, 6000)} [cut of ${said.length}]` : said, ...extra });
    save();
    console.log(`--- ${what} | ${typed}\n${said.slice(0, 1500)}`);
};
const tables = (store: string, word: string): string => run("/usr/bin/bun", [`${S}/rig/tables.ts`, person, store, word], { PATH: "/usr/bin:/bin", HOME: homeOf(person) }, `${S}/rig`).out;

if (probe === "reopen") {
    const label = "extra-reopen";
    setCell(person, label);
    const s5 = talk.sessions.s5 as { id: string; ref: string };
    let prompt: (t: string) => Promise<string>;
    let command: (t: string) => Promise<string>;
    let quit: () => Promise<void>;
    if (person.startsWith("p")) {
        const pi = await PiSession.open(repo, env, `${rec}/${label}.jsonl`, `--session ${s5.ref}`);
        prompt = (t) => pi.prompt(t);
        command = async (t) => (await pi.command(t)).join("\n");
        quit = () => pi.quit();
    } else {
        const oc = await OcSession.open(repo, env, `${rec}/${label}.jsonl`, s5.id);
        prompt = (t) => oc.prompt(t);
        command = (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); };
        quit = () => oc.quit();
    }
    act("the session of the dropped messages, opened again: a typed message", "Hello again.", (await prompt("Hello again.").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    await sleep(12_000);
    act("a second typed message", "And once more.", (await prompt("And once more.").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    await sleep(12_000);
    const captures = peerRecords(person, label).filter((r) => r.caller === "memory_capture");
    const sent = captures.map((r) => JSON.stringify(r.body ?? r.cut ?? {})).join("\n");
    act("what the reading for memory was sent in this cell", `${captures.length} calls`, `made-up words in the calls: ${[...new Set(sent.match(/qvx\d\dzed/g) ?? [])].sort().join(",") || "-"}; named by the scripted extractor: ${[...new Set(captures.map((r) => r.reply?.text ?? "").join("\n").match(/qvx\d\dzed/g) ?? [])].sort().join(",") || "-"}`);
    act("the status", "/eidnara-status", (await command("/eidnara-status")).replace(/[\s\S]*\*\*Memory:\*\*/, "**Memory:**").slice(0, 900));
    act("the list", "/eidnara-memory-mark list", (await command("/eidnara-memory-mark list")).slice(0, 1500));
    await quit();
} else if (probe === "clidelete") {
    const target = talk.sessions[arg ?? "s1"]?.id as string;
    act("rows of the session in the Memory Store before", "tables", tables("memory", target).slice(0, 2500));
    const done = run("opencode", ["session", "delete", target], env, repo, 120_000);
    act("the shell's delete", `opencode session delete ${target}`, done.out.slice(0, 1500), { exit: done.status });
    await sleep(5000);
    act("rows of the session in the Memory Store behind", "tables", tables("memory", target).slice(0, 2500));
    act("OpenCode's own list", "opencode session list", run("opencode", ["session", "list"], env, repo, 120_000).out.slice(0, 1200));
} else if (probe === "downdelete") {
    const target = talk.sessions[arg ?? "s2"]?.id as string;
    const oc = await OcSession.open(repo, env, `${rec}/extra-downdelete.jsonl`, talk.sessions.s4?.id as string);
    const stop = run("eidnara", ["daemon", "stop"], env, repo);
    act("the daemon stopped under an open OpenCode", "eidnara daemon stop", stop.out.slice(0, 400), { exit: stop.status });
    const response = await fetch(`${oc.url}/session/${target}`, { method: "DELETE" });
    act("the session deleted in OpenCode while the daemon is stopped", `DELETE /session/${target}`, `${response.status} ${(await response.text()).slice(0, 200)}`);
    await sleep(6000);
    act("what OpenCode told", "", oc.told.join("\n").slice(0, 1500));
    act("daemon status behind the delete", "eidnara daemon status", run("eidnara", ["daemon", "status"], env, repo).out.slice(0, 300));
    await oc.quit();
    act("rows of the session in the Memory Store, OpenCode closed with no later turn", "tables", tables("memory", target).slice(0, 2500));
} else if (probe === "turn") {
    const s = await open(person, `extra-turn-${arg ?? "1"}`);
    act("a new session's turn", "Hello.", (await s.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    await sleep(8000);
    act("what it told", "", s.told.filter((t) => !/^\[setStatus\]/.test(t)).join("\n").slice(0, 1500));
    await s.quit();
    for (const k of (arg ?? "").split(",").filter(Boolean)) act(`rows of session ${k} in the Memory Store behind the turn`, "tables", tables("memory", talk.sessions[k]?.id as string).slice(0, 2500));
} else if (probe === "named") {
    mkdirSync(`${repo}/docs`, { recursive: true });
    if (!existsSync(`${repo}/docs/qvx41zed-notes.md`)) writeFileSync(`${repo}/docs/qvx41zed-notes.md`, "# notes\n\nThe importer is slow on Mondays.\n");
    const s = await open(person, "extra-named");
    out.session = { ref: s.ref, id: s.id };
    act("a message that names a file, and the agent reads it", "read", (await s.prompt(`Please look at docs/qvx41zed-notes.md for me.\nCALL read {"path":"docs/qvx41zed-notes.md","offset":null,"limit":null}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    act("the agent writes a note", "eidnara_note", (await s.prompt(`Keep a note of this for later.\nCALL eidnara_note {"action":"write","content":"qvx42zed note: the importer fails on rows with an empty price"}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    act("the agent writes a memory with its tool", "eidnara_memory", (await s.prompt(`Remember this.\nCALL eidnara_memory {"action":"create","category":"FINDING","content":"The qvx43zed exporter drops the last row of a batch."}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    await sleep(6000);
    act("what it told", "", s.told.filter((t) => !/^\[setStatus\]/.test(t)).join("\n").slice(0, 1500));
    await s.quit();
} else if (probe === "first") {
    // A new session's first request, whole: which of the made-up words 41..43 and which file lines it holds.
    const label = `extra-first-${arg ?? "1"}`;
    const s = await open(person, label);
    await s.prompt("Hello.").catch(() => "");
    await sleep(800);
    const first = peerRecords(person, label).find((r) => r.caller === "conversation");
    const text = JSON.stringify(first?.body ?? first?.cut ?? {});
    const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0] ?? "";
    act("the new session's first request", "Hello.", `made-up words in the request: ${[...new Set(text.match(/qvx\d\dzed/g) ?? [])].sort().join(",") || "-"}\nin the block: ${[...new Set(block.match(/qvx\d\dzed/g) ?? [])].sort().join(",") || "-"}\nblock lines with 41, 42 or 43: ${block.split(/\\n/).filter((l) => /qvx4[123]zed/.test(l)).join(" || ").slice(0, 800) || "-"}\nelsewhere: ${(text.replace(block, "").match(/.{0,120}qvx4[123]zed.{0,80}/g) ?? []).join(" || ").slice(0, 900) || "-"}`);
    act("the agent reads its notes", "eidnara_note read all", (await s.prompt(`CALL eidnara_note {"action":"read","filter":"all"}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`)).slice(0, 200));
    await sleep(500);
    const last = peerRecords(person, label).filter((r) => r.caller === "conversation").at(-1);
    act("what the note tool answered (as the next request holds it)", "", (JSON.stringify(last?.body?.messages?.at(-1) ?? last?.cut ?? {}).match(/.{0,200}qvx42zed.{0,120}/g) ?? ["no qvx42zed in the tool's answer"]).join(" || ").slice(0, 1200));
    await s.quit();
} else throw new Error(`no such probe: ${probe}`);
out.scan = scan(person, `extra-${probe}${arg ? `-${arg}` : ""}`);
out.ended = new Date().toISOString();
save();
console.log(`-- scan\n${out.scan}`);
void MODEL;
process.exit(0);
