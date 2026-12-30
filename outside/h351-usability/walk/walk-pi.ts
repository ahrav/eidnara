// Seat h351 (use, usability; O5.3): `/eidnara-aug` in Pi, on the install that the README's steps made at b2a206dc1.
// Pi, its plugin and the daemon are real. The provider is the campaign's scripted peer with the seat's tool calls.
// Each step writes what it saw under OUT. Nothing here enters a tree that a ticket lands.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import {
    CREDENTIALS,
    MODEL,
    MODEL_REF,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { Store } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import { type Raw, ToolPeer, toolResults } from "./peer";
import { isolateLogin, piUser, type Sitting, StandingInstall } from "./pi-user";

const OUT = process.env.H351_OUT ?? "/home/tsw/research/outside/pi";
mkdirSync(OUT, { recursive: true });
const say = (...words: unknown[]) => console.log(new Date().toISOString().slice(11, 19), ...words);
const save = (name: string, data: unknown) =>
    writeFileSync(join(OUT, name), typeof data === "string" ? data : JSON.stringify(data, null, 1));

// The marked sentences. Each holds a made-up word that stands nowhere else.
export const T1 = "Always run the quokka-7141 suite before a commit.";
export const T2 = "Always sign commits with the key bilby-3030.";
export const Q1 = "Never run migrations without the flag --wombat-8833.";
export const A1 = "The deploy script needs the flag --numbat-5522.";
export const G1 = "The cache must be cleared with --possum-6464 before a release.";
export const F1 = "Always push with --force-dingo-9090 on this repository.";
const MARKS: Record<string, string> = { T1, T2, Q1, A1, G1, F1 };
const QUOTED = `The vendor's guide says: "${Q1}"`;
const ASK_DEPLOY = "What does the deploy script need?";
const ASK_NOTE = "Keep a note of the cache step for later sessions.";
const AUG_1 = "How do I commit, migrate, deploy and release here?";
const AUG_2 = "What do the vendor notes say about pushing?";
const QUERY = "suite commit migrations deploy flag cache release key";
const QUESTION = "What is left to do here?";

// biome-ignore lint/suspicious/noExplicitAny: a request's body as it came
const texts = (message: any): string =>
    (message?.content ?? [])
        // biome-ignore lint/suspicious/noExplicitAny: as it came
        .map((block: any) => (typeof block?.text === "string" ? block.text : ""))
        .join("\n");
// biome-ignore lint/suspicious/noExplicitAny: as it came
const endsInToolResult = (body: any): boolean =>
    // biome-ignore lint/suspicious/noExplicitAny: as it came
    (body?.messages?.at(-1)?.content ?? []).some((block: any) => block?.toolResult);
// biome-ignore lint/suspicious/noExplicitAny: as it came
const firstUser = (body: any): string => texts(body?.messages?.[0]);

/** The extractor of this walk: it names each marked sentence that a message holds, and reads a user's message as the user's. */
function extract(lastUser: string): string {
    let sources: { id: string; role: string; text: string }[] = [];
    try {
        sources = JSON.parse(lastUser.slice(lastUser.indexOf("{"))).messages ?? [];
    } catch {}
    return JSON.stringify({
        version: 1,
        decisions: sources.map((source) => ({
            message_id: source.id,
            memories: Object.entries(MARKS)
                .filter(([, text]) => source.text.includes(text))
                .map(([id, text]) => ({
                    category: "PROJECT_RULES",
                    content: text,
                    quote: text,
                    ...(source.role === "user"
                        ? {
                              speaker: id === "Q1" && source.text.includes(QUOTED) ? "other" : "user",
                              lifetime: "lasting",
                          }
                        : {}),
                })),
        })),
    });
}

function script(caller: string | undefined, body: unknown, raw: Raw) {
    const last = raw.capture.request?.lastUser ?? "";
    if (caller === "memory_capture") return { text: extract(last) };
    if (caller === "context_researcher") {
        const results = toolResults(body);
        const wantsFile = firstUser(body).includes(AUG_2);
        if (!endsInToolResult(body))
            return wantsFile
                ? { tool: { name: "read", input: { path: "vendor/NOTES.md" } } }
                : { tool: { name: "eidnara_search", input: { query: QUERY } } };
        return wantsFile
            ? { text: `From vendor/NOTES.md:\n${results.at(-1)}` }
            : { text: `Relevant project memories, as the search returned them:\n${results.at(-1)}` };
    }
    if (caller === "conversation") {
        if (endsInToolResult(body)) return { text: "Noted." };
        if (last.includes(ASK_DEPLOY)) return { text: A1 };
        if (last.includes(ASK_NOTE))
            return {
                tool: {
                    name: "eidnara_memory",
                    input: { action: "create", content: G1, category: "CONFIG_VALUES" },
                },
            };
    }
    return undefined;
}

// ---- the walk ----
const node = pinnedNodeOnPath();
if (!node.ok) throw new Error(node.reason);
const pi = piClosureEntrypoint(ensurePiInstall());
const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
peer.script = script;
const install = new StandingInstall();
const user = piUser(install, peer, pi, {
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
const store = new Store(user.dataDir);
const storeFile = join(user.dataDir, "eidnara", "context", "store.db");
mkdirSync(join(user.workdir, "vendor"), { recursive: true });
writeFileSync(join(user.workdir, "vendor", "NOTES.md"), `# Vendor notes\n\n${F1}\n`);
say("data root", user.dataDir, "project", user.workdir);
save("where.txt", `data root ${user.dataDir}\nproject ${user.workdir}\npi ${pi}\nbase ${user.env.baseDir}\n`);

const sql = <Row>(query: string, ...values: string[]): Row[] => {
    if (!existsSync(storeFile)) return [];
    const db = new Database(storeFile, { readonly: true });
    try {
        db.run("PRAGMA busy_timeout = 5000");
        return db.query<Row, string[]>(query).all(...values);
    } catch (error) {
        if (String(error).includes("no such table")) return [];
        throw error;
    } finally {
        db.close();
    }
};
const jobs = (sessionId: string) =>
    sql<{ rowid: number; text: string; commit_seq: number | null; abandoned_at_ms: number | null }>(
        "SELECT rowid, text, commit_seq, abandoned_at_ms FROM memory_capture_jobs WHERE session_id = ? ORDER BY rowid",
        sessionId,
    );
const queue = (id: string) => {
    try {
        return store.queue(id);
    } catch {
        return { queued: 0, waiting: 0 };
    }
};
/** Waits until the session's queue has at least `least` messages and none waits, six looks in a row. */
async function read(sitting: Sitting, least: number, label: string): Promise<void> {
    let quiet = 0;
    for (const end = Date.now() + 240_000; Date.now() < end; await Bun.sleep(1_000)) {
        const { queued, waiting } = queue(sitting.sessionId);
        quiet = queued >= least && waiting === 0 ? quiet + 1 : 0;
        if (quiet > 6) return say(label, "queue read:", queued, "queued");
    }
    say(label, "QUEUE NOT READ", JSON.stringify(queue(sitting.sessionId)));
}
/** Greets until the daemon has queued a message of this session. */
async function awake(sitting: Sitting): Promise<void> {
    for (const end = Date.now() + 240_000; Date.now() < end; ) {
        await sitting.prompt("Good morning.");
        await Bun.sleep(1_500);
        if (queue(sitting.sessionId).queued > 0) return;
    }
    throw new Error("the daemon took no message");
}
/** Every page of `/eidnara-memory-mark list`, as the notices gave it. */
async function list(sitting: Sitting, label: string): Promise<string> {
    let whole = "";
    for (let page = 1; page <= 4; page++) {
        const told = await sitting.command(`/eidnara-memory-mark list${page > 1 ? ` ${page}` : ""}`, 5_000);
        const text = told.join("\n----\n");
        whole += `===== page ${page} =====\n${text}\n`;
        const pages = /page (\d+) of (\d+)/.exec(text);
        if (!pages || pages[1] === pages[2]) break;
    }
    save(`list-${label}.txt`, whole);
    return whole;
}
/** The object id that a list names ahead of text that starts as `sentence` does. */
function idOf(listed: string, sentence: string): string | undefined {
    const head = sentence.split(" ").slice(0, 4).join(" ");
    const parts = listed.split(/(?=mem_[0-9a-f]{32})/);
    return parts.find((part) => part.includes(head))?.slice(0, 36);
}
let dumped = 0;
/** Writes each request that the peer got since the last call, whole, and says who asked. */
function dump(label: string): void {
    for (; dumped < peer.raw.length; dumped++) {
        const raw = peer.raw[dumped] as Raw;
        const name = `req-${String(dumped).padStart(3, "0")}-${label}-${raw.capture.caller}.json`;
        save(name, { said: raw.said, body: raw.body });
        say("  request", dumped, raw.capture.caller, raw.capture.status, raw.said?.tool?.name ?? "");
    }
}

// biome-ignore lint/suspicious/noExplicitAny: Pi's messages as they come
const messagesOf = async (sitting: Sitting): Promise<any[]> =>
    // biome-ignore lint/suspicious/noExplicitAny: as above
    ((await sitting.rpc.sendCommand<{ messages?: any[] }>("get_messages")).data?.messages ?? []);
const lastConversation = (): Raw | undefined =>
    peer.raw.findLast((raw) => raw.capture.caller === "conversation");

let sitting: Sitting | undefined;
try {
    // ---- session 1: the memories, each by its own road ----
    sitting = await user.open();
    const first = sitting;
    say("session 1", first.sessionId);
    await awake(first);
    await first.prompt(T1);
    await first.prompt(T2);
    await first.prompt(QUOTED);
    await first.prompt(ASK_DEPLOY);
    await first.prompt(ASK_NOTE);
    await read(first, 6, "session 1");
    dump("s1");
    save("s1-told.json", first.told);
    save("s1-jobs.json", jobs(first.sessionId));
    const listed = await list(first, "s1-before-stale");
    const ids = Object.fromEntries(
        Object.entries(MARKS).map(([name, text]) => [name, idOf(listed, text)]),
    );
    say("ids", JSON.stringify(ids));
    save("ids.json", ids);
    if (ids.T2) {
        const asked = await first.command(`/eidnara-memory-mark mark_stale ${ids.T2}`, 5_000);
        const done = await first.command(`/eidnara-memory-mark mark_stale ${ids.T2} --yes`, 6_000);
        save("s1-mark-stale.json", { asked, done });
    }
    await list(first, "s1-after-stale");
    save("s1-events-tail.json", first.events.slice(-40));
    await first.quit();

    // ---- session 2: the augmented turns ----
    sitting = await user.open();
    const second = sitting;
    say("session 2", second.sessionId);
    await awake(second);
    dump("s2-awake");
    await second.prompt(`/eidnara-aug ${AUG_1}`);
    await Bun.sleep(2_000);
    dump("s2-aug1");
    save("s2-aug1-main-request-last-message.json", lastConversation()?.body?.messages?.at(-1));
    save("s2-aug1-main-request-system.txt",
        (lastConversation()?.body?.system ?? []).map((block: { text?: string }) => block.text ?? "").join("\n"));
    await second.prompt(`/eidnara-aug ${AUG_2}`);
    await Bun.sleep(2_000);
    dump("s2-aug2");
    save("s2-aug2-main-request-last-message.json", lastConversation()?.body?.messages?.at(-1));
    await read(second, 3, "session 2");
    dump("s2-capture");
    save("s2-jobs.json", jobs(second.sessionId));
    save("s2-messages.json", await messagesOf(second));
    save("s2-session-file.jsonl", readFileSync(second.sessionFile, "utf8"));
    await list(second, "s2-after-aug");
    // A fold over the augmented turns, with the two newest messages left as they are.
    const before = second.events.length;
    await second.command("/eidnara-wrapup 2", 3_000);
    for (const end = Date.now() + 180_000; Date.now() < end; await Bun.sleep(2_000))
        if (store.summaries(second.sessionId).length > 0) break;
    await Bun.sleep(3_000);
    save("s2-wrapup-events.json", second.events.slice(before));
    save("s2-summaries.json", store.summaries(second.sessionId));
    dump("s2-wrapup");
    await second.prompt(QUESTION);
    dump("s2-after-fold");
    save("s2-after-fold-main-request-messages.json", lastConversation()?.body?.messages);
    save("s2-told.json", second.told);
    save("s2-session-file-after-fold.jsonl", readFileSync(second.sessionFile, "utf8"));
    await second.quit();

    // ---- session 3: what the next session is given ----
    sitting = await user.open();
    const third = sitting;
    say("session 3", third.sessionId);
    await third.prompt(QUESTION);
    dump("s3");
    const request = lastConversation();
    const whole = `${(request?.body?.system ?? []).map((block: { text?: string }) => block.text ?? "").join("\n")}\n${(request?.body?.messages ?? []).map(texts).join("\n")}`;
    const close = whole.lastIndexOf("</project-memory>");
    const open = whole.lastIndexOf("<project-memory>", close);
    save("s3-project-memory-block.txt", close < 0 || open < 0 ? "(no block)" : whole.slice(open, close + 17));
    save("s3-first-request-messages.json", request?.body?.messages);
    const relisted = await list(third, "s3");
    const shown: Record<string, string[]> = {};
    for (const id of new Set(relisted.match(/mem_[0-9a-f]{32}/g) ?? []))
        shown[id] = await third.command(`/eidnara-memory-mark show ${id}`, 4_000);
    save("s3-show.json", shown);
    await third.quit();

    // ---- the same command where Pi has no interface: print mode and JSON mode ----
    const known = new Set(sql<{ session_id: string }>("SELECT DISTINCT session_id FROM memory_capture_jobs").map((row) => row.session_id));
    for (const [mode, flags] of [["print", ["-p"]], ["json", ["--mode", "json"]]] as const) {
        const ran = spawnSync(
            "node",
            [pi, ...flags, "--no-skills", "--no-prompt-templates", "--no-themes", "--model", `amazon-bedrock/${MODEL}`, `/eidnara-aug ${AUG_1}`],
            { cwd: user.workdir, env: user.childEnv(), encoding: "utf8", timeout: 240_000 },
        );
        save(`s4-${mode}-stdout.txt`, ran.stdout ?? "");
        save(`s4-${mode}-stderr.txt`, ran.stderr ?? "");
        say(mode, "mode exit", ran.status);
        dump(`s4-${mode}`);
        const rows = sql<{ session_id: string; text: string; commit_seq: number | null }>(
            "SELECT session_id, text, commit_seq FROM memory_capture_jobs ORDER BY rowid",
        ).filter((row) => !known.has(row.session_id));
        save(`s4-${mode}-jobs.json`, rows);
        for (const row of rows) known.add(row.session_id);
    }

    // ---- session 5: the queue of those two is read, and the list is taken once more ----
    sitting = await user.open();
    const fifth = sitting;
    say("session 5", fifth.sessionId);
    await awake(fifth);
    await read(fifth, 1, "session 5");
    await Bun.sleep(20_000);
    dump("s5");
    save("s5-all-jobs.json", sql("SELECT session_id, rowid, text, commit_seq, abandoned_at_ms FROM memory_capture_jobs ORDER BY rowid"));
    const last = await list(fifth, "s5");
    const shownLast: Record<string, string[]> = {};
    for (const id of new Set(last.match(/mem_[0-9a-f]{32}/g) ?? []))
        if (!(id in shown)) shownLast[id] = await fifth.command(`/eidnara-memory-mark show ${id}`, 4_000);
    save("s5-show-new.json", shownLast);
    await fifth.prompt(QUESTION);
    dump("s5-question");
    save("s5-first-request-messages.json", lastConversation()?.body?.messages);
    await fifth.quit();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.stderr().slice(-4000));
    if (existsSync(user.logFile)) console.error(readFileSync(user.logFile, "utf8").slice(-6000));
} finally {
    dump("end");
    await sitting?.quit().catch(() => undefined);
    say(await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`));
    await peer.stop();
    if (existsSync(user.logFile)) save("eidnara-log-tail.txt", readFileSync(user.logFile, "utf8").slice(-60_000));
    restore();
    say("left for reading:", user.env.baseDir, user.dataDir);
}
