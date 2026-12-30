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

const OUT = process.env.H351_OUT ?? `/home/tsw/research/outside/oc-${process.env.H351_RESEARCHER ?? "fold"}`;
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
    context_researcher: process.env.H351_RESEARCHER === "none" ? undefined : process.env.H351_RESEARCHER === "disabled" ? { disable: true } : { model: MODEL_REF },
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


let sitting: OcSitting | undefined;
try {
    sitting = await user.open();
    const first = sitting;
    say("session 1", first.sessionId);
    await awake(first);
    for (const text of [T1, T2, QUOTED, ASK_DEPLOY, ASK_NOTE]) await first.prompt(text);
    await read(first, 6, "session 1");
    dump("s1");
    await augment(first, AUG_1, "s1-aug1");
    save("s1-told.json", first.told);
    save("s1-models.json", peer.raw.map((raw) => ({ caller: raw.capture.caller, model: raw.capture.modelId, status: raw.capture.status })));
    if (process.env.H351_RESEARCHER === undefined) {
        // A fold over the augmented turn: turns enough behind it, then the wrapup.
        for (let turn = 1; turn <= 10; turn++) await first.prompt(`Filler turn ${turn}: go on with the next step.`);
        await read(first, 12, "session 1 fillers");
        const isFolded = () =>
            peer.raw.some((raw) => raw.capture.caller === "history_summarizer" && JSON.stringify(raw.body).includes("migrate, deploy"));
        for (let round = 1; round <= 3 && !isFolded(); round++) {
            const had = store.summaries(first.sessionId).length;
            save(`s1-wrapup-${round}.txt`, await first.command("eidnara-wrapup", "2"));
            for (const end = Date.now() + 120_000; Date.now() < end; await Bun.sleep(2_000))
                if (store.summaries(first.sessionId).length > had) break;
            await Bun.sleep(3_000);
            say("wrapup round", round, "summaries", store.summaries(first.sessionId).length, "reached the augmented turn:", isFolded());
        }
        dump("s1-wrapup");
        save("s1-summaries.json", store.summaries(first.sessionId));
        await first.prompt(QUESTION);
        dump("s1-after-fold");
        save("s1-after-fold-main-request-messages.json", lastConversation(QUESTION)?.body?.messages);
    }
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
