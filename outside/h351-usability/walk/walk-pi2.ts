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

const OUT = process.env.H351_OUT ?? "/home/tsw/research/outside/pi2";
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

import { PiScreen } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/screen";

/** Pi started by hand with `flags`, while the peer goes on answering. */
async function byHand(flags: string[], prompt: string, label: string): Promise<void> {
    const child = Bun.spawn(
        ["node", pi, ...flags, "--no-skills", "--no-prompt-templates", "--no-themes", "--model", `amazon-bedrock/${MODEL}`, prompt],
        { cwd: user.workdir, env: user.childEnv(), stdout: "pipe", stderr: "pipe", stdin: "ignore" },
    );
    const timer = setTimeout(() => child.kill("SIGKILL"), 150_000);
    const [out, err, code] = await Promise.all([
        new Response(child.stdout).text(),
        new Response(child.stderr).text(),
        child.exited,
    ]);
    clearTimeout(timer);
    save(`${label}-stdout.txt`, out);
    save(`${label}-stderr.txt`, err);
    say(label, "exit", code, "stdout bytes", out.length, "stderr bytes", err.length);
    await Bun.sleep(2_000);
    dump(label);
}

let sitting: Sitting | undefined;
let screen: PiScreen | undefined;
try {
    // ---- session 1: the memories, each by its own road, as in the first walk ----
    sitting = await user.open();
    const first = sitting;
    say("session 1", first.sessionId);
    await awake(first);
    for (const text of [T1, T2, QUOTED, ASK_DEPLOY, ASK_NOTE]) await first.prompt(text);
    await read(first, 6, "session 1");
    const listed = await list(first, "s1-before-stale");
    const stale = idOf(listed, T2);
    if (stale) save("s1-mark-stale.json", await first.command(`/eidnara-memory-mark mark_stale ${stale}`, 6_000));
    await list(first, "s1-after-stale");
    dump("s1");
    await first.quit();

    // ---- session 2: one augmented turn, then turns enough for a fold to reach it ----
    sitting = await user.open();
    const second = sitting;
    say("session 2", second.sessionId);
    await awake(second);
    await second.prompt(`/eidnara-aug ${AUG_1}`);
    for (let turn = 1; turn <= 10; turn++) await second.prompt(`Filler turn ${turn}: go on with the next step.`);
    await read(second, 12, "session 2");
    dump("s2-turns");
    const isFolded = () =>
        peer.raw.some(
            (raw) => raw.capture.caller === "history_summarizer" && JSON.stringify(raw.body).includes("migrate, deploy"),
        );
    for (let round = 1; round <= 3 && !isFolded(); round++) {
        const had = store.summaries(second.sessionId).length;
        await second.command("/eidnara-wrapup 2", 3_000);
        for (const end = Date.now() + 120_000; Date.now() < end; await Bun.sleep(2_000))
            if (store.summaries(second.sessionId).length > had) break;
        await Bun.sleep(3_000);
        say("wrapup round", round, "summaries", store.summaries(second.sessionId).length, "reached the augmented turn:", isFolded());
    }
    dump("s2-wrapup");
    save("s2-summaries.json", store.summaries(second.sessionId));
    await second.prompt(QUESTION);
    dump("s2-after-fold");
    save("s2-after-fold-main-request-messages.json", lastConversation()?.body?.messages);
    save("s2-told.json", second.told);
    save("s2-session-file-after-fold.jsonl", readFileSync(second.sessionFile, "utf8"));
    save("s2-messages.json", await messagesOf(second));
    await second.quit();
    sitting = undefined;

    // ---- the same command typed at Pi's terminal ----
    screen = new PiScreen(pi, user.workdir, user.childEnv());
    await screen.until(MODEL);
    await screen.say(`/eidnara-aug ${AUG_1}`);
    await screen.until("bedrock peer answer").catch((error) => say("terminal:", String(error).slice(0, 300)));
    await Bun.sleep(2_000);
    save("tui-screen-after-aug.txt", screen.text());
    await screen.quit().catch(() => undefined);
    screen = undefined;
    dump("tui");

    // ---- the same command where Pi has no interface ----
    await byHand(["-p"], `/eidnara-aug ${AUG_1}`, "s4-print");
    await byHand(["--mode", "json"], `/eidnara-aug ${AUG_1}`, "s4-json");
    save("s4-jobs.json", sql("SELECT session_id, rowid, length(text) AS bytes, substr(text, 1, 4000) AS text, commit_seq, abandoned_at_ms FROM memory_capture_jobs ORDER BY rowid DESC LIMIT 8"));

    // ---- session 5: what waited is read, and the list is taken once more ----
    sitting = await user.open();
    const fifth = sitting;
    say("session 5", fifth.sessionId);
    await awake(fifth);
    await read(fifth, 1, "session 5");
    await Bun.sleep(15_000);
    dump("s5");
    const last = await list(fifth, "s5");
    const shown: Record<string, string[]> = {};
    for (const id of new Set(last.match(/mem_[0-9a-f]{32}/g) ?? []))
        shown[id] = await fifth.command(`/eidnara-memory-mark show ${id}`, 3_000);
    save("s5-show.json", shown);
    await fifth.quit();
    sitting = undefined;
    say("WALK DONE");
} catch (error) {
    say("FAILED", error);
    console.error(sitting?.stderr().slice(-4000));
    if (screen) save("tui-screen-at-failure.txt", screen.text());
} finally {
    dump("end");
    await screen?.close().catch(() => undefined);
    await sitting?.quit().catch(() => undefined);
    say(await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`));
    await peer.stop();
    if (existsSync(user.logFile)) save("eidnara-log-tail.txt", readFileSync(user.logFile, "utf8").slice(-80_000));
    restore();
    say("left for reading:", user.env.baseDir, user.dataDir);
}
