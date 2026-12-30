// Seat h378: the ground of each walk: the scripted peer behind a TLS front, the README's install, one OpenCode user
// with a data root of their own, and the readers of what the person and the provider were given.
import { Database } from "bun:sqlite";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startTlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import { Store } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import { agentScript, MARK, type Script, texts } from "./cells";
import { CREDENTIALS, isolateLogin, MODEL_REF, type OcSitting, openCodeUser, StandingInstall } from "./lib";
import { type Raw, ToolPeer } from "./peer";

// biome-ignore lint/suspicious/noExplicitAny: JSON as it came
type Any = any;

export const say = (...words: unknown[]) => console.log(new Date().toISOString().slice(11, 19), ...words);

export async function ground(name: string, config: Record<string, unknown> = {}, extra?: Script, window = 30_000) {
    const OUT = `/home/tsw/research/outside/${name}`;
    mkdirSync(OUT, { recursive: true });
    const save = (file: string, data: unknown) =>
        writeFileSync(join(OUT, file), typeof data === "string" ? data : JSON.stringify(data, null, 1));
    const restore = isolateLogin();
    const peer = new ToolPeer(CREDENTIALS);
    await peer.start();
    const front = await startTlsFront(peer);
    const install = new StandingInstall();
    const user = openCodeUser(
        install,
        front,
        {
            history_summarizer: { model: MODEL_REF },
            memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
            ...config,
        },
        window,
    );
    peer.script = agentScript(extra);
    const store = new Store(user.dataDir);
    const storeFile = join(user.dataDir, "eidnara", "context", "store.db");
    say("data root", user.dataDir, "project", user.workdir);
    save("where.txt", `data root ${user.dataDir}\nproject ${user.workdir}\nbase ${user.base}\n`);

    const queue = (id: string) => {
        try {
            return store.queue(id);
        } catch {
            return { queued: 0, waiting: 0 };
        }
    };
    const sql = (text: string): Any[] => {
        if (!existsSync(storeFile)) return [];
        const db = new Database(storeFile, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            return db.query(text).all();
        } catch (error) {
            return [{ error: String(error) }];
        } finally {
            db.close();
        }
    };
    const jobs = () =>
        sql("SELECT session_id, rowid, length(text) AS bytes, substr(text, 1, 4000) AS text, commit_seq, abandoned_at_ms FROM memory_capture_jobs ORDER BY rowid");
    /** Waits until the capture queue of the sitting's session has `least` jobs and none of them waits. */
    async function read(sitting: OcSitting, least: number, label: string, ms = 300_000): Promise<void> {
        let quiet = 0;
        for (const end = Date.now() + ms; Date.now() < end; await Bun.sleep(1_000)) {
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
        for (let page = 1; page <= 6; page++) {
            const text = await sitting.command("eidnara-memory-mark", page > 1 ? `list ${page}` : "list");
            whole += `===== page ${page} =====\n${text}\n`;
            const pages = /page (\d+) of (\d+)/.exec(text);
            if (!pages || pages[1] === pages[2]) break;
        }
        save(`list-${label}.txt`, whole);
        return whole;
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
    const conversations = (): Raw[] =>
        peer.raw.filter((raw) => raw.capture.caller === "conversation" && !raw.capture.system.includes("You are a title generator"));
    const lastConversation = (holding: string): Raw | undefined =>
        conversations().findLast((raw) => (raw.body?.messages ?? []).map(texts).join("\n").includes(holding));
    /** The marked words of a text, each once, sorted. */
    const marks = (text: string): string[] => [...new Set(text.match(MARK) ?? [])].sort();
    const end = async (sitting?: OcSitting) => {
        dump("end");
        await sitting?.close().catch(() => undefined);
        say(await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`));
        await front.stop();
        await peer.stop();
        restore();
        if (process.env.H378_KEEP !== "1") user.remove();
    };
    return { OUT, save, peer, front, install, user, store, storeFile, queue, sql, jobs, read, awake, list, dump, conversations, lastConversation, marks, end };
}
