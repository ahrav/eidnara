/**
 * Which root an OpenCode session in a folder of a checkout goes by, against the real daemon: the folder's own where the
 * daemon keeps anything for it there that a session could miss, else the checkout's (#2384). Each folder is given its state
 * while no `.git` stands above it, when it is a project of its own, as every folder was under an earlier release. No
 * summarizer model is named, so a message waits. A plugin that always goes by one of the two roots fails, and so does one
 * that asks by what a read shows.
 */
import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { KernelClient, TokenCache } from "@eidnara/opencode/shared/kernel-client";
import { sharedFolderNotice } from "@eidnara/opencode/shared/memory-project";
import {
    EIDNARA_MEMORY_ACTOR,
    executeEidnaraMemory,
} from "@eidnara/opencode/tools/eidnara-memory/execute";
import { runProjectsCommand } from "../../cli/src/commands/projects";
import { waitFor } from "../src/harness-primitives";
import { createdId } from "../src/memory-tool-results";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { awaitStore, memoryId } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { dialDaemon } from "../src/rust-runner/dial";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();
const TYPED = "Name every temporary file with the prefix zq17.";
const CONTENT = "The harbour crane is serviced on Fridays.";

interface CommandCall {
    command: (opts: {
        path: { id: string };
        body: { command: string; arguments: string; model: string };
    }) => Promise<{ error?: unknown }>;
}

describe.skipIf(!prereqs.ok)("an OpenCode session in a folder of a checkout", () => {
    let h: RustTestHarness<HermeticHostStack>;

    beforeAll(async () => {
        const memory = { auto_capture: true };
        h = await RustTestHarness.createWithHost({ eidnaraConfig: { memory } }, async (env) =>
            HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: { memory },
            }),
        );
        await awaitStore(h.host, h.env.workdir);
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    /** Sends a request on a route at `folder`, as a session of `principal` or of nobody. */
    const requestAt =
        (folder: string, principal?: string) =>
        (body: unknown): Promise<Record<string, unknown>> => {
            const named = principal === undefined ? {} : { principal };
            const session = `at-${principal ?? "nobody"}`;
            const identity = { project_root: folder, harness: "opencode", session, ...named };
            const own = { ...(body as object), session_id: session };
            return h.host.contextRequest(identity, own);
        };

    /** The memory tool's answer for a session at `folder`. What a named person creates by it is kept for that person alone. */
    const useTool = async (folder: string, args: object, principal?: string): Promise<string> => {
        const request = requestAt(folder, principal);
        const kept = (body: unknown) => {
            const { operations, ...rest } = body as { operations?: { spec?: object }[] };
            if (principal === undefined || !operations) return body;
            const spec = (own?: object) => own && { ...own, principal_only: true };
            const hers = operations.map((op) => ({ ...op, spec: spec(op.spec) }));
            return { ...rest, operations: hers };
        };
        const client = new KernelClient({
            transport: {
                connectionFileExists: () => true,
                call: ({ body }) => request(kept(body)),
                ensureRoute: async () => undefined,
            },
            tokens: new TokenCache(),
            enabled: true,
            sessionId: `at-${principal ?? "nobody"}`,
            projectRoot: folder,
        });
        const { action } = args as { action: "create" | "archive" };
        return executeEidnaraMemory({
            client,
            action,
            args,
            identity: { sessionId: "tool", toolCallId: `${action}-${folder}` },
            actor: EIDNARA_MEMORY_ACTOR,
            disputeAdmitted: false,
        });
    };
    const create = async (folder: string, principal?: string): Promise<string> =>
        createdId(
            await useTool(
                folder,
                { action: "create", content: CONTENT, category: "PROJECT_RULES" },
                principal,
            ),
        );
    const offer = async (folder: string, principal?: string) => {
        const messages = [{ id: "m-1", role: "user", text: TYPED }];
        const request = { method: "memory.capture", project_root: folder, messages };
        const answer = await requestAt(folder, principal)(request);
        expect(answer).toMatchObject({ state: "accepted" });
    };
    const rowsFor = async (folder: string, principal?: string) => {
        const read = { method: "kernel.read", project_root: folder, surface: "explicit_search" };
        return (await requestAt(folder, principal)({ ...read, gated: false })).rows;
    };

    const command = async (sessionId: string, args: string): Promise<string> => {
        const session = h.client.session as typeof h.client.session & CommandCall;
        const model = `mock-anthropic/${MOCK_MODEL_ID}`;
        const body = { command: "eidnara-memory-mark", arguments: args, model };
        return String((await session.command({ path: { id: sessionId }, body })).error);
    };

    /** The roots under which the daemon has accepted a pass of the session. */
    const rootsOf = (sessionId: string): string[] => {
        const store = join(h.env.dataDir, "eidnara", "context", "store.db");
        const db = new Database(store, { readonly: true });
        try {
            return db
                .query<{ project_root: string }, [string]>(
                    "SELECT project_root FROM transform_session_roots WHERE session_id = ?",
                )
                .all(sessionId)
                .map(({ project_root }) => project_root);
        } finally {
            db.close();
        }
    };

    type State = (folder: string) => Promise<unknown>;
    const rejected: State = async (folder) => {
        const id = await create(folder);
        const said = await command(await h.createSession(folder), `explicit_reject ${id} --yes`);
        expect(said).toContain(id);
        expect(await rowsFor(folder)).toEqual([]);
    };
    const keptForAlice: State = async (folder) => {
        await create(folder, "alice");
        expect(await rowsFor(folder, "alice")).toHaveLength(1);
        expect(await rowsFor(folder)).toEqual([]);
    };
    const archived: State = async (folder) => {
        const id = await create(folder);
        await useTool(folder, { action: "archive", objectId: id, reason: "It is done." });
    };

    it.each<[string, "folder" | "root", State]>([
        ["nothing", "root", async () => undefined],
        ["a live rule", "folder", (folder) => create(folder)],
        ["a rejected rule alone, which no read shows", "folder", rejected],
        ["a rule kept for another person alone", "folder", keptForAlice],
        ["a message that waits", "folder", (folder) => offer(folder)],
        ["a retired rule alone, which nobody would be given", "root", archived],
        ["another person's waiting message alone", "folder", (folder) => offer(folder, "bob")],
    ])(
        "goes by the right root where the folder's own key holds %s: the %s",
        async (name, goesBy, make) => {
            const checkout = join(realpathSync(h.env.workdir), "..", name.replaceAll(/\W+/g, "-"));
            const folder = join(checkout, "services", "api");
            mkdirSync(folder, { recursive: true });
            const [root = "", own = ""] = [checkout, folder].map((at) => realpathSync(at));
            await make(own);
            mkdirSync(join(root, ".git"));

            const sessionId = await h.createSession(own);
            await h.sendPrompt(sessionId, TYPED);
            const at = goesBy === "folder" ? own : root;
            expect(rootsOf(sessionId)).toEqual([at]);
            const list = await command(sessionId, "list");
            const notice = sharedFolderNotice(own, root) ?? "";
            expect(list.includes(notice)).toBe(goesBy === "root");
            const isQueued = () =>
                captureJobs(h.env.dataDir).some((job) => job.session_id === sessionId);
            await waitFor(
                "the typed message in the queue",
                () => isQueued() || undefined,
                60_000,
                () => h.diagnosticLog().slice(-4_000),
            );
        },
        300_000,
    );

    it("is listed by `eidnara projects` beside its checkout where it keeps a rule of its own", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "listed");
        const folder = join(root, "docs");
        mkdirSync(folder, { recursive: true });
        await create(folder);
        mkdirSync(join(root, ".git"));
        await create(root);
        // The command names a project by its path while the store keeps a session's row for it.
        for (const at of [folder, root]) await h.sendPrompt(await h.createSession(at), TYPED);
        const out: string[] = [];
        let code = 1;
        // A read of the daemon's that takes more than a second says to run the command again.
        for (let run = 0; run < 3 && code !== 0; run++) {
            if (out.length > 0) expect(out.splice(0).join()).toContain("Run the command again");
            code = await runProjectsCommand([], {
                connect: (connectionFile) =>
                    dialDaemon({ connectionFile, requestTimeoutMs: 5_000 }),
                env: { XDG_DATA_HOME: h.env.dataDir },
                stdout: (text) => out.push(...text.split("\n")),
                stderr: (text) => out.push(text),
            });
        }
        const listed = out.filter((line) => line.startsWith(root));
        expect([code, listed.map((line) => line.split("  ", 1)[0])]).toEqual([0, [root, folder]]);
        for (const line of listed) expect(line).toContain("  memories stored: 1  ");
    }, 300_000);

    // The store's own rule on a session whose earlier messages it keeps for another project.
    it("refuses at the checkout's root what a session says whose earlier messages stand under its folder's key, and takes it under the folder", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "held-by-its-folder");
        const folder = join(root, "docs");
        mkdirSync(folder, { recursive: true });
        const says = async (at: string, id: string, text: string) => {
            const session = "ses-held-by-its-folder";
            const identity = { project_root: at, harness: "opencode", session };
            const messages = [{ id, role: "user", text }];
            const body = { method: "memory.capture", session_id: session, project_root: at };
            return (await h.host.contextRequest(identity, { ...body, messages })).state;
        };
        expect(await says(folder, "m-1", TYPED)).toBe("accepted");
        mkdirSync(join(root, ".git"));
        const later = "Name every branch with the prefix kd42.";
        expect(await says(root, "m-2", later)).toBe("project_mismatch");
        expect(await says(folder, "m-2", later)).toBe("accepted");
    }, 300_000);

    it("goes on by the folder in a session that keeps a note alone there, a dismissed one too, and reads it", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "noted");
        const folder = join(root, "docs");
        mkdirSync(join(folder, ".git"), { recursive: true });
        const off = { eidnaraConfig: { memory: { auto_capture: false } } };
        await h.restart(off);
        const sessionId = await h.createSession(folder);
        const note = async (input: Record<string, unknown>) => {
            const call = { tool: "eidnara_note", input, prompt: "Go on." };
            return (await runScriptedToolCall(h, sessionId, call)).resultText;
        };
        const written = await note({ action: "write", content: "Ask about the crane first." });
        rmSync(join(folder, ".git"), { recursive: true });
        mkdirSync(join(root, ".git"));
        await h.restart(off);
        expect(await note({ action: "read" })).toContain("Ask about the crane first.");
        await note({ action: "dismiss", note_id: Number(/#(\d+)/.exec(written)?.[1]) });
        await h.restart(off);
        expect(await note({ action: "read", filter: "dismissed" })).toContain("the crane first.");
        expect(rootsOf(sessionId)).toEqual([folder]);
    }, 300_000);

    it("goes on by the checkout in a resumed session whose history is at the root alone, and reads its note there", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "resumed-at-root");
        const folder = join(root, "src");
        mkdirSync(folder, { recursive: true });
        mkdirSync(join(root, ".git"));
        const off = { eidnaraConfig: { memory: { auto_capture: false } } };
        await h.restart(off);
        const sessionId = await h.createSession(folder);
        const note = async (input: Record<string, unknown>) => {
            const call = { tool: "eidnara_note", input, prompt: "Go on." };
            return (await runScriptedToolCall(h, sessionId, call)).resultText;
        };
        await note({ action: "write", content: "Ask about the quay next." });
        // The folder refuses the note's read of a session whose history is at the root, and that is no use of the folder.
        await h.restart(off);
        expect(await note({ action: "read" })).toContain("Ask about the quay next.");
        expect(rootsOf(sessionId)).toEqual([root]);
    }, 300_000);

    // Rejects a daemon that asks a person's mark on a session at the root of its history alone, and one that lets a
    // discovery pass where it refuses the pass.
    it.each<["root" | "folder"]>([
        ["root"],
        ["folder"],
    ])("leaves a session to the name that it was served under, with its history at the checkout's %s: another name's pass and discovery are refused at the root and in the folder", async (keptAt) => {
        const root = join(realpathSync(h.env.workdir), "..", `named-at-${keptAt}`);
        const folder = join(root, "src");
        const kept = keptAt === "root" ? root : folder;
        // With a `.git` of its own the folder is a project, so the session's history and its note stand under it.
        mkdirSync(join(kept, ".git"), { recursive: true });
        mkdirSync(folder, { recursive: true });
        const as = (principal: string) =>
            h.restart({ eidnaraConfig: { principal, memory: { auto_capture: false } } });
        await as("alice");
        const sessionId = await h.createSession(folder);
        const input = { action: "write", content: "Ask about the buoy next." };
        await runScriptedToolCall(h, sessionId, { tool: "eidnara_note", input, prompt: "Go on." });
        // The root of the session's passes, and her mark on it there.
        const hers = rootsOf(sessionId).sort();
        expect(hers).toEqual([kept, expect.stringMatching(/principal:[0-9a-f]{64}$/)]);
        if (keptAt === "folder") {
            rmSync(join(folder, ".git"), { recursive: true });
            mkdirSync(join(root, ".git"));
        }
        await as("bob");
        await h.sendPrompt(sessionId, "What is next?");
        expect(rootsOf(sessionId).sort()).toEqual(hers);
        for (const at of [root, folder]) {
            const identity = { project_root: at, harness: "opencode", session: sessionId };
            const asked = h.host.contextRequest(
                { ...identity, principal: "bob" },
                { method: "transform.boundary", session_id: sessionId },
            );
            await expect(asked).rejects.toMatchObject({ code: "session_unresolved" });
        }
    }, 300_000);

    // README, of a folder that holds a message: it "stays a project of its own in OpenCode, also once a name is set". Rejects a
    // count of the messages of the session's own name alone.
    it("stays apart by a message that waits there under no name once the user sets one", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "named-later");
        const folder = join(root, "docs");
        mkdirSync(folder, { recursive: true });
        const session = "ses-of-nobody";
        const identity = { project_root: folder, harness: "opencode", session };
        const messages = [{ id: "m-1", role: "user", text: TYPED }];
        const body = { method: "memory.capture", session_id: session, project_root: folder };
        const taken = await h.host.contextRequest(identity, { ...body, messages });
        expect(taken).toMatchObject({ state: "accepted" });
        mkdirSync(join(root, ".git"));
        await h.restart({ eidnaraConfig: { principal: "alice", memory: { auto_capture: true } } });
        const sessionId = await h.createSession(folder);
        await h.sendPrompt(sessionId, "Name every branch with the prefix kd42.");
        expect(rootsOf(sessionId).filter((at) => !/principal:[0-9a-f]{64}$/.test(at))).toEqual([
            folder,
        ]);
    }, 300_000);

    // README, of a file that gives no JSON object: an earlier version stands in for it, but "in OpenCode none does for the file
    // at the root of a checkout where the session starts below that root". Rejects a request that holds the checkout's rule
    // there, a message that is taken meanwhile, one that is lost, and a folder in use that is taken for an unused one since
    // its queue is not counted while its memory is off.
    it("has memory and capture off in a folder while the settings file at its checkout's root gives no object, and keeps what was typed for its own project once it is right", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "broken-above");
        const [folder = "", used = ""] = ["docs", "used"].map((name) => join(root, name));
        for (const at of [folder, used, join(root, ".eidnara")]) mkdirSync(at, { recursive: true });
        const session = "ses-before-the-checkout";
        const identity = { project_root: used, harness: "opencode", session };
        const messages = [{ id: "m-1", role: "user", text: TYPED }];
        const body = { method: "memory.capture", session_id: session, project_root: used };
        const taken = await h.host.contextRequest(identity, { ...body, messages });
        expect(taken).toMatchObject({ state: "accepted" });
        mkdirSync(join(root, ".git"));
        const file = join(root, ".eidnara", "eidnara.jsonc");
        writeFileSync(file, "{}");
        await h.restart({ eidnaraConfig: { memory: { auto_capture: true } } });
        const rule = "The ferry timetable is printed on Mondays.";
        const id = memoryId("broken-above");
        const seeded = await h.host.memorySeed(await create(root), id, "PROJECT_RULES", rule);
        expect(seeded.visibility).toBe("automatic");
        const digestOf = (at: string) => createHash("sha256").update(at).digest("hex");
        /** The roots in whose queues a line with `word` stands. */
        const queued = (word: string) => {
            const db = new Database(join(h.env.dataDir, "eidnara", "context", "store.db"), {
                readonly: true,
            });
            try {
                const sql = "SELECT DISTINCT project FROM memory_capture_jobs WHERE instr(text, ?)";
                const held = db.query<{ project: string }, [string]>(sql).all(word);
                const named = new Map([root, folder, used].map((at) => [digestOf(at), at]));
                return held.map(({ project }) => named.get(project) ?? project);
            } finally {
                db.close();
            }
        };
        /** Waits until the line stands in a queue, and holds that this is the one of `at` alone. */
        const isQueued = async (word: string, at = root) => {
            await waitFor(
                `"${word}" in the queue`,
                () => queued(word).length > 0 || undefined,
                60_000,
                () => h.diagnosticLog().slice(-4_000),
            );
            expect([word, queued(word)]).toEqual([word, [at]]);
        };
        /** Types a line with `word` and answers whether the request held the checkout's rule. */
        const says = async (sessionId: string, word: string): Promise<boolean> => {
            await h.sendPrompt(sessionId, `Name every file with the prefix ${word}.`);
            return h.lastMainWireSerialized().includes(rule);
        };
        const open = await h.createSession(folder);
        for (const [sessionId, word] of [
            [await h.createSession(root), "amber"],
            [open, "birch"],
        ] as const) {
            expect([word, await says(sessionId, word)]).toEqual([word, true]);
            await isQueued(word);
        }
        writeFileSync(file, "{");
        const below = await h.createSession(folder);
        const inUsed = await h.createSession(used);
        expect(await says(below, "cedar")).toBe(false);
        expect(await says(inUsed, "dogwood")).toBe(false);
        expect([rootsOf(below), rootsOf(inUsed)]).toEqual([[root], [used]]);
        // At the root the earlier version stands in, and the session that was open keeps its memory.
        expect(await says(open, "fir")).toBe(true);
        expect(await says(await h.createSession(root), "elder")).toBe(true);
        await isQueued("elder");
        for (const word of ["cedar", "dogwood", "fir"])
            expect([word, queued(word)]).toEqual([word, []]);
        writeFileSync(file, "{}");
        expect(await says(below, "gum")).toBe(true);
        await says(open, "hazel");
        for (const word of ["cedar", "gum", "fir", "hazel"]) await isQueued(word);
        const counted = { method: "memory.capture.status", project_root: folder };
        expect(await requestAt(folder)(counted)).toMatchObject({
            pending: 0,
            completed: 0,
            failed: 0,
        });
        // The route of the folder in use was bound with memory off, so its session goes on behind a new start.
        await h.restart({ eidnaraConfig: { memory: { auto_capture: true } } });
        await says(inUsed, "ivy");
        for (const word of ["dogwood", "ivy"]) await isQueued(word, used);
    }, 600_000);

    it("captures what is typed in a resumed session: under the folder that is in use, and under the checkout where nothing was captured before", async () => {
        const root = join(realpathSync(h.env.workdir), "..", "resumed");
        const [used = "", unused = ""] = ["used", "unused"].map((name) => join(root, name));
        for (const folder of [used, unused]) mkdirSync(folder, { recursive: true });
        const begin = async (folder: string, auto_capture: boolean) => {
            await h.restart({ eidnaraConfig: { memory: { auto_capture } } });
            const sessionId = await h.createSession(folder);
            await h.sendPrompt(sessionId, TYPED);
            expect(rootsOf(sessionId)).toEqual([folder]);
            return sessionId;
        };
        const inUnused = await begin(unused, false);
        const inUsed = await begin(used, true);
        mkdirSync(join(root, ".git"));
        await h.restart({ eidnaraConfig: { memory: { auto_capture: true } } });
        const later = "Name every branch with the prefix kd42.";
        for (const sessionId of [inUnused, inUsed]) await h.sendPrompt(sessionId, later);
        expect(rootsOf(inUsed)).toEqual([used]);
        expect(rootsOf(inUnused).sort()).toEqual([root, unused]);
        const waiting = async (folder: string) =>
            (await requestAt(folder)({ method: "memory.capture.status", project_root: folder }))
                .pending;
        await waitFor(
            "both later messages in the queue",
            () => captureJobs(h.env.dataDir).filter(({ text }) => text === later).length === 2,
            60_000,
            () => h.diagnosticLog().slice(-4_000),
        );
        const [byUsed, byUnused, byRoot] = await Promise.all([used, unused, root].map(waiting));
        expect(byUsed).toBeGreaterThanOrEqual(2);
        expect(byUnused).toBe(0);
        expect(byRoot).toBeGreaterThanOrEqual(1);
    }, 600_000);
});
