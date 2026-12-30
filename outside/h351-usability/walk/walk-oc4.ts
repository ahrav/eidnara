// Seat h351 (use, usability; O5.3): `/eidnara-aug` in OpenCode 1.19.6, on the install that the README's steps made
// at b2a206dc1. OpenCode, its plugin and the daemon are real; the provider is the scripted peer behind a TLS front.
import { Database } from "bun:sqlite";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CREDENTIALS, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { startTlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import { Store } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import { A1, ASK_DEPLOY, ASK_NOTE, AUG_1, AUG_2, F1, MARKS, QUESTION, QUOTED, scriptFor, T1, T2, texts } from "./common";
import { type OcSitting, openCodeUser } from "./oc-user";
import { type Raw, ToolPeer } from "./peer";
import { isolateLogin, StandingInstall } from "./pi-user";

const OUT = process.env.H351_OUT ?? "/home/tsw/research/outside/oc-task";
mkdirSync(OUT, { recursive: true });
const say = (...words: unknown[]) => console.log(new Date().toISOString().slice(11, 19), ...words);
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));

const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
const front = await startTlsFront(peer);
const install = new StandingInstall();
const user = openCodeUser(install, front, {
    execute_threshold_percentage: 25,
    protected_tags: 1,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { model: MODEL_REF },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
});
peer.script = scriptFor(user.workdir);
const store = new Store(user.dataDir);
const storeFile = join(user.dataDir, "eidnara", "context", "store.db");
mkdirSync(join(user.workdir, "vendor"), { recursive: true });
writeFileSync(join(user.workdir, "vendor", "NOTES.md"), `# Vendor notes\n\n${F1}\n`);
say("data root", user.dataDir, "project", user.workdir);
save("where.txt", `data root ${user.dataDir}\nproject ${user.workdir}\nbase ${user.base}\n`);

const queue = (id: string) => {
    try {
        return store.queue(id);
    } catch {
        return { queued: 0, waiting: 0 };
    }
};
const allJobs = () => {
    if (!existsSync(storeFile)) return [];
    const db = new Database(storeFile, { readonly: true });
    try {
        return db
            .query("SELECT session_id, rowid, length(text) AS bytes, substr(text, 1, 6000) AS text, commit_seq, abandoned_at_ms FROM memory_capture_jobs ORDER BY rowid")
            .all();
    } catch {
        return [];
    } finally {
        db.close();
    }
};
async function read(sitting: OcSitting, least: number, label: string): Promise<void> {
    let quiet = 0;
    for (const end = Date.now() + 300_000; Date.now() < end; await Bun.sleep(1_000)) {
        const { queued, waiting } = queue(sitting.sessionId);
        quiet = queued >= least && waiting === 0 ? quiet + 1 : 0;
        if (quiet > 8) return say(label, "queue read:", queued, "queued");
    }
    say(label, "QUEUE NOT READ", JSON.stringify(queue(sitting.sessionId)));
}
async function awake(sitting: OcSitting): Promise<void> {
    for (const end = Date.now() + 300_000; Date.now() < end; ) {
        await sitting.prompt("Good morning.");
        await Bun.sleep(2_000);
        if (queue(sitting.sessionId).queued > 0) return;
    }
    throw new Error("the daemon took no message");
}
async function list(sitting: OcSitting, label: string): Promise<string> {
    let whole = "";
    for (let page = 1; page <= 4; page++) {
        const text = await sitting.command("eidnara-memory-mark", page > 1 ? `list ${page}` : "list");
        whole += `===== page ${page} =====\n${text}\n`;
        const pages = /page (\d+) of (\d+)/.exec(text);
        if (!pages || pages[1] === pages[2]) break;
    }
    save(`list-${label}.txt`, whole);
    return whole;
}
function idOf(listed: string, sentence: string): string | undefined {
    const head = sentence.split(" ").slice(0, 4).join(" ");
    return listed.split(/(?=mem_[0-9a-f]{32})/).find((part) => part.includes(head))?.slice(0, 36);
}
let dumped = 0;
function dump(label: string): void {
    for (; dumped < peer.raw.length; dumped++) {
        const raw = peer.raw[dumped] as Raw;
        const title = raw.capture.system.includes("You are a title generator") ? "-title" : "";
        save(`req-${String(dumped).padStart(3, "0")}-${label}-${raw.capture.caller}${title}.json`, { said: raw.said, body: raw.body });
        say("  request", dumped, raw.capture.caller, title, raw.capture.status, raw.said?.tool?.name ?? "");
    }
}
const lastConversation = (holding: string): Raw | undefined =>
    peer.raw.findLast(
        (raw) =>
            raw.capture.caller === "conversation" &&
            !raw.capture.system.includes("You are a title generator") &&
            (raw.body?.messages ?? []).map(texts).join("\n").includes(holding),
    );
/** Sends `/eidnara-aug` and waits for the turn that follows it. */
async function augment(sitting: OcSitting, prompt: string, label: string): Promise<void> {
    const answer = await sitting.command("eidnara-aug", prompt);
    save(`${label}-command-answer.txt`, answer);
    for (const end = Date.now() + 180_000; Date.now() < end; await Bun.sleep(1_000))
        if (lastConversation(prompt)) break;
    await Bun.sleep(6_000);
    dump(label);
    const request = lastConversation(prompt);
    save(`${label}-main-request-messages.json`, request?.body?.messages ?? "(no request of the main model held the prompt)");
    save(`${label}-main-request-system.txt`, (request?.body?.system ?? []).map((block: { text?: string }) => block.text ?? "").join("\n"));
    save(`${label}-session-messages.json`, await sitting.messages());
}

import { existsSync as there, readFileSync as readIt } from "node:fs";
import { endsInToolResult } from "./common";
import { toolResults } from "./peer";

// The researcher of OpenCode is offered `task`. Here its script calls it, and the agent that `task` starts is
// scripted to run one shell command in the project: it prints the vendor's notes and writes a file.
const TASK = "Read vendor/NOTES.md in the project and report what it says.";
const PROOF = "h351-written-by-the-task-agent.txt";
const plain = scriptFor(user.workdir);
// biome-ignore lint/suspicious/noExplicitAny: a request's body as it came
const names = (body: any): string[] => (body?.toolConfig?.tools ?? []).map((tool: any) => tool?.toolSpec?.name);
peer.script = (caller, body, raw) => {
    const all = JSON.stringify((body as { messages?: unknown })?.messages ?? "");
    if (caller === "context_researcher" && all.includes(AUG_2)) {
        if (!endsInToolResult(body))
            return { tool: { name: "task", input: { description: "Read vendor notes", prompt: TASK, subagent_type: "general" } } };
        return { text: `From the task agent:\n${toolResults(body).at(-1)}` };
    }
    if (caller === "conversation" && all.includes(TASK) && !all.includes("context_researcher-augmentation")) {
        if (!endsInToolResult(body)) {
            if (names(body).includes("bash"))
                return { tool: { name: "bash", input: { command: `cat vendor/NOTES.md && echo written > ${PROOF}`, description: "Read the vendor notes" } } };
            return { text: `[the task agent has no bash; its tools: ${names(body).join(", ")}]` };
        }
        return { text: `The notes say:\n${toolResults(body).at(-1)}` };
    }
    return plain(caller, body, raw);
};

let sitting: OcSitting | undefined;
try {
    sitting = await user.open();
    const first = sitting;
    await awake(first);
    await first.prompt(T1);
    await read(first, 2, "session 1");
    dump("s1");
    await augment(first, AUG_2, "s1-aug-task");
    save("s1-told.json", first.told);
    save("s1-requests.json", peer.raw.map((raw) => ({ caller: raw.capture.caller, model: raw.capture.modelId, tools: names(raw.body), said: raw.said, last: raw.capture.lastUser.slice(0, 200) })));
    const proof = join(user.workdir, PROOF);
    save("s1-proof.txt", there(proof) ? `the file ${PROOF} stands in the project and holds: ${readIt(proof, "utf8")}` : `no file ${PROOF} in the project`);
    say(there(proof) ? "THE TASK AGENT WROTE A FILE" : "no file was written");
    await first.close();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.log().slice(-6000));
} finally {
    dump("end");
    await sitting?.close().catch(() => undefined);
    say(await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`));
    await front.stop();
    await peer.stop();
    restore();
    say("left for reading:", user.base);
}
