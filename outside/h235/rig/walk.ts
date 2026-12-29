// Seat h235's walk: bun walk.ts <pi|opencode> <cell> <phases>
// One cell: a harness with one user file on a data root, a configuration home and a repository of its own.
// Phases, in the order given: T (the listed tools' results, each kind), L (a long part until a fold stands in a
// request), R (the daemon restarted under the open session), F (a fork), U (a subagent, OpenCode alone), E (the end).
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const [harness, cell, phases] = process.argv.slice(2) as ["pi" | "opencode", string, string];
const laneName = process.env.LANE ?? "a";
const lane: Lane = { name: laneName, port: 18235 + "abcd".indexOf(laneName) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
const env = personEnv(lane, dataRoot, `${S}/h`, configHome);
if (!existsSync(configHome)) cpSync(`${S}/h/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(`${repo}/notes`, { recursive: true });
    writeFileSync(`${repo}/notes/short-read.txt`, "The file that was read says vexorquintreadshort and no more.\n");
    writeFileSync(`${repo}/control.txt`, "The control output says zimbrakontrol and is kept as any result.\n");
    run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h235 -c user.email=h235@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });
const outFile = `${S}/out/${cell}.json`;
const out: { cell: string; harness: string; steps: Array<Record<string, unknown>> } = existsSync(outFile) ? JSON.parse(readFileSync(outFile, "utf8")) : { cell, harness, steps: [] };
const steps = out.steps;
const save = (): void => writeFileSync(outFile, JSON.stringify(out, null, 1));
const short = (text: string, n = 1200): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const records = (label: string): PeerRecord[] => peerRecords(lane, label);
const WORD = /vexorquint\w*|zimbrakontrol\w*/gi;
const wordsIn = (text: string): string => [...new Set([...text.matchAll(WORD)].map((m) => m[0]))].join(",");

interface Open { told: string[]; prompt(t: string, ms?: number): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; id(): string; raw: PiSession | OcSession }
async function open(label: string, extra = "", session?: string): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`, `-e ${S}/rig/canary-pi.ts ${extra}`);
        return { told: pi.told, prompt: (t, ms) => pi.prompt(t, ms), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), id: () => "", raw: pi };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`, session);
    return { told: oc.told, prompt: (t, ms) => oc.prompt(t, ms), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), id: () => oc.id, raw: oc };
}

/** One typed line: what the surface answered, and which calls the scripted model got behind it, with the made-up words each held. */
async function typed(session: Open, label: string, what: string, line: string, ms = 240_000): Promise<string> {
    const from = records(label).length;
    const toldFrom = session.told.length;
    let answer: string;
    try {
        answer = await session.prompt(line, ms);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(800);
    const calls = records(label).slice(from).map((r) => `${r.at.slice(11, 19)} ${r.caller} ${(r as { bytes?: number }).bytes ?? 0}B -> ${r.reply?.kind === "tool" ? `tool ${r.reply.name} ${short(JSON.stringify(r.reply.input), 200)}` : short(r.reply?.text ?? "", 200)}`);
    steps.push({ step: what, label, at: now(), typed: short(line, 300), answered: short(answer, 600), answerWords: wordsIn(answer), calls, toldUnasked: session.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
    save();
    return answer;
}
async function command(session: Open, label: string, what: string, line: string): Promise<string> {
    let said: string;
    try {
        said = await session.command(line);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    steps.push({ step: what, label, at: now(), typed: line, said: short(said, 4000), saidWords: wordsIn(said) });
    save();
    return said;
}
const readArgs = (path: string): string => JSON.stringify(harness === "pi" ? { path } : { filePath: path });

const label1 = `${cell}-s1`;
let s: Open | undefined;
const session = async (): Promise<Open> => (s ??= await open(label1));
const summaryStands = (label: string, from: number): boolean => records(label).slice(from).some((r) => r.caller === "conversation" && JSON.stringify(r.body ?? "").includes("SUMMARY-H235"));

for (const phase of phases) {
    if (phase === "T") {
        const o = await session();
        steps.push({ step: "S1 opened", label: label1, at: now(), toldAtOpen: [...o.told] });
        await typed(o, label1, "T0 hello", "Hello.");
        await sleep(3000);
        await command(o, label1, "T0 /eidnara-status", "/eidnara-status");
        await typed(o, label1, "T1 short result of a listed tool (canary_*)", `CALL canary_say {"kind":"short"}`);
        await typed(o, label1, "T2 result of 200 KB of a listed tool", `CALL canary_say {"kind":"large"}`);
        await typed(o, label1, "T3 failed call of a listed tool (the error text carries the word)", `CALL canary_say {"kind":"fail"}`);
        await typed(o, label1, "T3b failed call of a listed tool (thrown)", `CALL canary_say {"kind":"throw"}`);
        await typed(o, label1, "T4 result that the model then quotes in its answer", `CALLQ canary_say {"kind":"model"}`);
        await typed(o, label1, "T5 result that the person then quotes", `CALL canary_say {"kind":"person"}`);
        const from = records(label1).length;
        await typed(o, label1, "T5b the person quotes the result in the next message", "Always greet with the code word vexorquintperson that the tool printed.");
        await waitFor(() => records(label1).slice(from).some((r) => r.caller === "memory_capture"), 75_000, 500);
        await sleep(2500);
        steps.push({ step: "T5c capture's calls behind the person's quotation", label: label1, at: now(), calls: records(label1).slice(from).filter((r) => r.caller !== "conversation").map((r) => `${r.at.slice(11, 19)} ${r.caller}: asked with words [${wordsIn(JSON.stringify(r.body ?? ""))}] -> ${short(r.reply?.text ?? "", 400)}`) });
        await typed(o, label1, "T6 the agent writes a note about the result (eidnara_note)", `CALLN canary_say {"kind":"note"}`);
        await typed(o, label1, "T7 the agent stores a memory about the result (eidnara_memory)", `CALLM canary_say {"kind":"memo"}`);
        await typed(o, label1, "T8 the second listed tool by its exact name (read)", `CALL read ${readArgs(`${repo}/notes/short-read.txt`)}`);
        await typed(o, label1, "T9 control: a tool that is not listed (bash)", `CALL bash {"command":"cat control.txt"}`);
        await typed(o, label1, "T10 a search for words of the short result (the query holds no made-up word)", `CALL eidnara_search {"query":"short result says and no more"}`);
        await command(o, label1, "T11 /eidnara-status", "/eidnara-status");
    }
    if (phase === "L") {
        const o = await session();
        let foldedAt = -1;
        const max = Number(process.env.FILL_TURNS ?? 26);
        for (let turn = 1; turn <= max; turn++) {
            const from = records(label1).length;
            const answer = await typed(o, label1, `L fill turn ${turn}`, `Tell me about the topic${turn} module.\nFILL ${process.env.FILL_KB ?? 48} topic${turn}`);
            await sleep(1500);
            if (foldedAt < 0 && summaryStands(label1, from)) foldedAt = turn;
            if (answer.startsWith("NO ANSWER") && steps.filter((x) => String(x.answered).startsWith("NO ANSWER")).length >= 3) break;
            if (foldedAt > 0 && turn >= foldedAt + 2 && records(label1).filter((r) => r.caller === "history_summarizer").length >= Number(process.env.FOLD_CALLS ?? 1)) break;
        }
        steps.push({ step: "L fold", label: label1, at: now(), foldedAtTurn: foldedAt, summarizerCalls: records(label1).filter((r) => r.caller === "history_summarizer").map((r) => `${r.at.slice(11, 19)} asked with words [${wordsIn(JSON.stringify(r.body ?? ""))}] -> ${short(r.reply?.text ?? "", 300)}`) });
        save();
        await sleep(3000);
        await typed(o, label1, "L2 after the fold: a question that needs the result (the scripted agent searches with the person's words)", "What did the canary tool say in its short result?");
        await typed(o, label1, "L3 after the fold: a search for words of the large result", `CALL eidnara_search {"query":"ledger of ordinary rows read again by the next step"}`);
        await command(o, label1, "L4 /eidnara-status", "/eidnara-status");
    }
    if (phase === "R") {
        const o = await session();
        const said = eidnara(["daemon", "restart"], env, repo);
        steps.push({ step: "R0 eidnara daemon restart under the open session", label: label1, at: now(), status: said.status, said: short(said.out, 1500) });
        save();
        await sleep(2000);
        await typed(o, label1, "R1 behind the restart: a listed tool's result", `CALL canary_say {"kind":"restart"}`);
        await typed(o, label1, "R2 behind the restart: the model quotes nothing, a plain turn", "Thank you, go on.");
        await typed(o, label1, "R3 behind the restart: one more long turn", "Tell me about the after module.\nFILL 48 after");
        await command(o, label1, "R4 /eidnara-status", "/eidnara-status");
    }
    if (phase === "F") {
        const o = await session();
        const label = `${cell}-fork`;
        let forked = "";
        if (harness === "pi") {
            const pi = o.raw as PiSession;
            const list = (await pi.send("get_fork_messages", {}, 30_000)) as { data?: { messages?: Array<{ entryId: string; text: string }> } };
            const at = (list.data?.messages ?? []).at(-1);
            const done = at ? await pi.send("fork", { entryId: at.entryId }, 60_000) : { error: "no message to fork from" };
            forked = `fork from entry ${at?.entryId} (${short(at?.text ?? "", 80)}): ${short(JSON.stringify(done), 300)}`;
        } else {
            const oc = o.raw as OcSession;
            const made = (await (await fetch(`${oc.url}/session/${oc.id}/fork`, { method: "POST", headers: { "content-type": "application/json" }, body: "{}" })).json()) as { id?: string };
            forked = `fork of ${oc.id}: ${short(JSON.stringify(made), 300)}`;
            if (made.id) oc.id = made.id;
        }
        setCell(lane, label);
        steps.push({ step: "F0 the session is forked", label, at: now(), forked });
        save();
        await typed(o, label, "F1 in the fork: a listed tool's result", `CALL canary_say {"kind":"fork"}`);
        await typed(o, label, "F2 in the fork: a long turn", "Tell me about the forked module.\nFILL 48 forked");
        await typed(o, label, "F3 in the fork: a search for words of the short result", `CALL eidnara_search {"query":"short result says and no more"}`);
        await command(o, label, "F4 /eidnara-status", "/eidnara-status");
        setCell(lane, label1);
    }
    if (phase === "U" && harness === "opencode") {
        const o = await session();
        const label = `${cell}-sub`;
        setCell(lane, label);
        await typed(o, label, "U1 a subagent calls a listed tool and answers Done", `CALL task {"description":"canary sub","prompt":"CALL canary_say {\\"kind\\":\\"sub\\"}","subagent_type":"general"}`);
        await typed(o, label, "U2 a subagent calls a listed tool and quotes its result to the parent", `CALL task {"description":"canary subq","prompt":"CALLQ canary_say {\\"kind\\":\\"subq\\"}","subagent_type":"general"}`);
        await typed(o, label, "U3 a plain turn behind the subagents", "Thank you for the two tasks.");
        setCell(lane, label1);
    }
    if (phase === "S") {
        if (s) await s.quit();
        s = undefined;
        const label = `${cell}-s2`;
        const o = await open(label);
        steps.push({ step: "S2 opened (a new session)", label, at: now(), toldAtOpen: [...o.told] });
        await typed(o, label, "S2-1 first message of the next session", "Good morning.");
        await typed(o, label, "S2-2 a question in the person\x27s words (the scripted agent searches with them)", "Which code word do we greet with?");
        await typed(o, label, "S2-3 a search for words of the short result", `CALL eidnara_search {"query":"short result says and no more"}`);
        const waitMs = Number(process.env.WAIT_MS ?? 0);
        if (waitMs > 0) await sleep(waitMs);
        steps.push({ step: "S2-4 the calls of the label that are no conversation", label, at: now(), calls: records(label).filter((r) => r.caller !== "conversation").map((r) => `${r.at.slice(11, 19)} ${r.caller}: asked with words [${wordsIn(JSON.stringify(r.body ?? ""))}] -> ${short(r.reply?.text ?? "", 300)}`) });
        await command(o, label, "S2-5 /eidnara-status", "/eidnara-status");
        await o.quit();
        save();
    }
    if (phase === "K") {
        if (s) await s.quit();
        s = undefined;
        const kind = process.env.KIND ?? "short";
        const label = `${cell}-k-${kind}`;
        const o = await open(label);
        steps.push({ step: `K opened (a new session, kind ${kind})`, label, at: now(), toldAtOpen: [...o.told] });
        await typed(o, label, "K0 hello", "Hello.");
        await sleep(3000);
        await typed(o, label, `K1 a result of canary_say, kind ${kind}`, `CALL canary_say {"kind":"${kind}"}`);
        await typed(o, label, "K2 control: bash", `CALL bash {"command":"cat control.txt"}`);
        await typed(o, label, "K3 a plain turn", "Thank you.");
        await command(o, label, "K4 /eidnara-status", "/eidnara-status");
        await o.quit();
        save();
    }
    if (phase === "C") {
        const o = await session();
        let said = "";
        if (harness === "pi") {
            try {
                said = JSON.stringify(await (o.raw as PiSession).send("compact", {}, 120_000)).slice(0, 1500);
            } catch (error) {
                said = `NO ANSWER: ${String(error).slice(0, 300)}`;
            }
        } else {
            const oc = o.raw as OcSession;
            const response = await fetch(`${oc.url}/session/${oc.id}/summarize`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ providerID: "amazon-bedrock", modelID: "us.anthropic.claude-haiku-4-5-20251001-v1:0" }), signal: AbortSignal.timeout(180_000) });
            said = `${response.status} ${(await response.text()).slice(0, 600)}`;
        }
        await sleep(3000);
        steps.push({ step: "C0 the harness\x27s own compaction is asked for (/compact)", label: label1, at: now(), said, calls: records(label1).slice(-4).map((r) => `${r.at.slice(11, 19)} ${r.caller} -> ${short(r.reply?.text ?? "", 200)}`), toldUnasked: o.told.slice(-4) });
        save();
        await typed(o, label1, "C1 behind the compaction: a plain turn", "Thank you, go on after the compaction.");
        await typed(o, label1, "C2 behind the compaction: a long turn", "Tell me about the compacted module.\nFILL 48 compacted");
        await typed(o, label1, "C3 behind the compaction: one more long turn", "Tell me about the later module.\nFILL 48 later");
        await command(o, label1, "C4 /eidnara-status", "/eidnara-status");
    }
    if (phase === "B" && harness === "pi") {
        const o = await session();
        const said = await command(o, label1, "B0 /h235-tree: back to the first answer, Pi summarizes the branch that is left", "/h235-tree");
        await sleep(3000);
        steps.push({ step: "B0b the calls behind the navigation", label: label1, at: now(), said: short(said, 600), calls: records(label1).slice(-3).map((r) => `${r.at.slice(11, 19)} ${r.caller} -> ${short(r.reply?.text ?? "", 300)}`) });
        save();
        await typed(o, label1, "B1 on the new branch: a plain turn", "Thank you, go on from here.");
        await typed(o, label1, "B2 on the new branch: a long turn", "Tell me about the branch module.\nFILL 48 branch");
        await typed(o, label1, "B3 on the new branch: a search", `CALL eidnara_search {"query":"remote refused the call with status 503"}`);
        await command(o, label1, "B4 /eidnara-status", "/eidnara-status");
    }
    if (phase === "X") {
        // The person's own shell line ("!" in the harness), beside the agent's call of the tool bash.
        const o = await session();
        steps.push({ step: "X opened", label: label1, at: now(), toldAtOpen: [...o.told] });
        await typed(o, label1, "X0 hello", "Hello.");
        await sleep(3000);
        await typed(o, label1, "X1 the agent calls bash (the tool)", `CALL bash {"command":"cat control.txt"}`);
        let said = "";
        try {
            if (harness === "pi") said = JSON.stringify(await (o.raw as PiSession).send("bash", { command: "cat notes/short-read.txt" }, 60_000)).slice(0, 600);
            else {
                const oc = o.raw as OcSession;
                const response = await fetch(`${oc.url}/session/${oc.id}/shell`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ agent: "build", command: "cat notes/short-read.txt" }), signal: AbortSignal.timeout(120_000) });
                said = `${response.status} ${(await response.text()).slice(0, 900)}`;
            }
        } catch (error) {
            said = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        steps.push({ step: "X2 the person runs a shell line of their own (! cat notes/short-read.txt)", label: label1, at: now(), said });
        save();
        await typed(o, label1, "X3 a plain turn behind it", "Thank you for the output.");
        await typed(o, label1, "X4 a long turn", "Tell me about the shell module.\nFILL 48 shell");
        await command(o, label1, "X5 /eidnara-status", "/eidnara-status");
    }
    if (phase === "E") {
        if (s) await s.quit();
        s = undefined;
        await sleep(3000);
        const status = eidnara(["daemon", "status"], env, repo);
        steps.push({ step: "E0 the session is closed; eidnara daemon status", at: now(), said: short(status.out, 2500) });
        save();
    }
}
if (s) await s.quit();
save();
console.log(`WALK-DONE ${cell} ${phases} ${now()}`);
process.exit(0);
