/**
 * A session that a person deletes in OpenCode while Eidnara is off (#2384), by the road of an installed build: she types
 * a rule in each of three sessions, which wait to be read for memory, sets `"enabled": false` in her own file, runs
 * `opencode session delete` for two of them, whose process ends at once, and turns Eidnara on again. A plugin that is
 * off and hears of no deletion fails, and so does one that notes it behind a timer which the process's end cuts off: the
 * first start hands both sentences to the model, and the store keeps both words. One whose note holds the project's
 * queue for good, or whose deletion goes by the project, fails on the session that she kept.
 */
import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import {
    MOCK_MODEL_ID,
    openCodeChildEnv,
    userEidnaraConfigPath,
} from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { storedRows } from "../src/standing-rules";
import { captureConfig, ScriptedModel } from "../src/statement-roads";

const prereqs = RustTestHarness.detectPrereqs();
const CONFIG = captureConfig(`mock-anthropic/${MOCK_MODEL_ID}`);
/** The rules of the two sessions that she deletes and of the one that she keeps, each with a word of its own. */
const RULES = ["Name every temporary file with the prefix zq17.", "Begin every branch with hx42."];
const KEPT = "Write every changelog entry under the heading kp93.";
const WORDS = ["zq17", "hx42", "kp93"];
const TABLES = "SELECT name FROM sqlite_master WHERE type='table'";

describe.skipIf(!prereqs.ok)("an OpenCode session deleted while Eidnara is off", () => {
    let h: RustTestHarness<HermeticHostStack>;

    // The mock's plain answer forms no extraction, so what is typed ahead of the scripted model waits on.
    beforeAll(async () => {
        h = await RustTestHarness.createWithHost({ eidnaraConfig: CONFIG.plugin }, async (env) =>
            HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonConfig: CONFIG.daemon,
            }),
        );
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    /** Each table of the daemon's store and of its memory in which a row holds one of the words, as text or in bytes. */
    function places(): string[] {
        const context = join(h.env.dataDir, "eidnara", "context");
        const files = [join(context, "store.db"), join(context, "kernel", "kernel.sqlite")];
        return files.flatMap((file) => {
            const db = new Database(file, { readonly: true });
            try {
                const tables = db.query<{ name: string }, []>(TABLES).all();
                return tables.flatMap(({ name }) => {
                    const rows = db.query<object, []>(`SELECT * FROM "${name}"`).all();
                    const held = rows
                        .flatMap((row) => Object.values(row))
                        .map((value) => (value instanceof Uint8Array ? Buffer.from(value) : value))
                        .join("\n");
                    return WORDS.filter((word) => held.includes(word)).map((w) => `${w} ${name}`);
                });
            } finally {
                db.close();
            }
        });
    }

    /** `opencode session delete` of the installed OpenCode with the built plugin, as she runs it at a shell. */
    function deleteAtShell(sessionId: string): void {
        // OpenCode reads its project directory from `PWD` ahead of its own, and each command has locks of its own. The
        // plugin's log goes where the fixture's own does.
        const cwd = h.env.workdir;
        const state = join(h.env.cacheDir, sessionId);
        const extraEnv = { PWD: cwd, XDG_STATE_HOME: state, EIDNARA_LOG_PATH: h.logPath };
        const env = openCodeChildEnv(h.env, { fixtureKey: true, extraEnv });
        const options = { cwd, env, timeout: 60_000, killSignal: "SIGKILL" } as const;
        const command = ["opencode", "session", "delete", sessionId];
        const { exitCode, stdout, stderr } = Bun.spawnSync(command, options);
        expect(exitCode, `${stdout}\n${stderr}`).toBe(0);
    }

    it("leaves neither word in the store and hands no sentence that waited to the model once Eidnara is on again, but the kept session's", async () => {
        const sessions: string[] = [];
        for (const rule of [...RULES, KEPT]) {
            sessions.push(await h.createSession());
            await h.sendPrompt(sessions.at(-1) ?? "", rule);
        }
        // The control: the measure finds each word in the history of its session and in the queue, where it waits.
        const stands = WORDS.flatMap((word) => [`${word} tags`, `${word} memory_capture_jobs`]);
        await waitFor(
            "each sentence in the history and in the queue",
            () => stands.every((place) => places().includes(place)) || undefined,
            60_000,
            () => `${places()}\n${h.diagnosticLog().slice(-4_000)}`,
        );

        await h.opencode.kill();
        const file = userEidnaraConfigPath(h.env);
        const off = { ...JSON.parse(readFileSync(file, "utf8")), enabled: false };
        writeFileSync(file, JSON.stringify(off));
        const deleted = sessions.slice(0, 2);
        for (const session of deleted) deleteAtShell(session);
        // Nothing is deleted while Eidnara is off: a note names each deleted session and no other, and each word stands.
        const notes = join(h.env.dataDir, "eidnara", "context", "deletions");
        const read = (name: string) => JSON.parse(readFileSync(join(notes, name), "utf8"));
        const noted = () => [...new Set(readdirSync(notes).map((name) => read(name).sessionId))];
        expect(noted().sort()).toEqual([...deleted].sort());
        expect(places()).toEqual(expect.arrayContaining(stands));

        const model = new ScriptedModel([...RULES, KEPT]);
        model.install(h.mock);
        const before = h.requests().length;
        await h.restart({ eidnaraConfig: CONFIG.plugin });
        const next = await h.createSession();
        const identity = { project_root: h.env.workdir, harness: "opencode", session: next };
        // The kept session stays closed, so its sentence is read from the queue alone, where it waits behind the two
        // others. A turn's end that found a deletion still out leaves the queue to the next one.
        let askedAt = 0;
        let held: string[] = [];
        await waitFor(
            "a memory of the kept session's sentence",
            async () => {
                if (Date.now() - askedAt > 30_000)
                    askedAt = await h.sendPrompt(next, "Please go on.").then(() => Date.now());
                held = (await storedRows(h.host, identity)).map(({ summary }) => summary);
                return held.some((text) => text.includes(KEPT)) || undefined;
            },
            180_000,
            () => `${held}\n${[...model.offered.keys()]}\n${h.diagnosticLog().slice(-4_000)}`,
        );
        const ofThese = (text: string) => WORDS.some((word) => text.includes(word));
        expect(held.filter(ofThese)).toEqual([`User stated: ${KEPT}`]);
        // Every request that a model got behind the return, whole: the kept word is the control.
        const sent = JSON.stringify(h.requests().slice(before));
        expect(WORDS.map((word) => sent.includes(word))).toEqual([false, false, true]);
        expect(places().filter((place) => !place.startsWith("kp93"))).toEqual([]);
        expect(places()).toContain("kp93 tags");
        expect(noted()).toEqual([]);
    }, 600_000);
});
