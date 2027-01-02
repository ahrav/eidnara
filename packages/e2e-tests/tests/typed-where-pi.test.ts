/**
 * Where a rule goes that a person typed to Pi in a folder of a checkout while no daemon ran, once the folder is a repository
 * of its own (#1324): to the checkout's project, in which it was typed, or nowhere, and she is told that; what is typed in
 * the session from then on goes to the folder's. The first pass in the folder has the daemon keep the model's answers of its
 * window there, and behind such a row it refuses the rule to the checkout's project. A plugin that hands in everything of a
 * session at the root of the day fails both tests, and one that says nothing of the refusal fails the second.
 */
import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { shownFilePath } from "../../opencode-plugin/src/config/schema/eidnara";
import { waitFor } from "../src/harness-primitives";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const RULE = "Name every temporary file with the prefix zq17.";
const NEXT = "Begin every branch with hx42.";
const CONTROL = "Write every changelog entry under the heading kp93.";
const NO_ANSWER = { status: 400, type: "invalid_request_error", message: "not now" };
const refusedIn = (path: string): string => {
    const checkout = shownFilePath(path, 1_000);
    return `Not all that you typed in ${checkout} is in that project's memory: Eidnara took this session for another folder, or under another name than the one it has now, or under none, before it had stored it. Type it in ${checkout} in a new session if it should hold.`;
};

/** What became of the rule: the projects that keep it, those of the control and of the next words, and what Pi showed. */
async function typedWithNoDaemon(isAnswered: boolean) {
    const env = createPiIsolatedEnv();
    const dataDir = join(env.baseDir, "host");
    mkdirSync(dataDir);
    const memory = { auto_capture: true };
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonConfig: { memory },
    });
    const projectsOf = (text: string): string[] => {
        const store = join(dataDir, "eidnara", "context", "store.db");
        const db = new Database(store, { readonly: true });
        try {
            return db
                .query<{ project: string }, [string]>(
                    "SELECT project FROM memory_capture_jobs WHERE role = 'user' AND text = ?",
                )
                .all(text)
                .map(({ project }) => project);
        } finally {
            db.close();
        }
    };
    const stored = (text: string) =>
        waitFor(
            `the source of "${text}"`,
            () => (projectsOf(text).length > 0 ? projectsOf(text) : undefined),
            60_000,
            () => stack.hostLog().slice(-4_000),
        );
    const checkout = realpathSync(env.workdir);
    const folder = join(checkout, "app");
    const shown: string[] = [];
    const running: PiTestHarness[] = [];
    const close = async (): Promise<void> => running.pop()?.dispose();
    const open = async (workdir: string, sessionFile?: string): Promise<PiTestHarness> => {
        await close();
        const h = await PiTestHarness.create({
            env: { ...env, workdir },
            sessionFile,
            eidnaraConfig: { host: { connection_file: stack.connectionFile }, memory },
        });
        running.push(h);
        h.onEvent(({ method, message }) => method === "notify" && shown.push(String(message)));
        return h;
    };
    try {
        mkdirSync(join(checkout, ".git"));
        mkdirSync(folder);
        await awaitStore(stack, checkout);
        await (await open(checkout)).sendPrompt(CONTROL);
        const ofCheckout = await stored(CONTROL);

        await stack.crashHost();
        const away = await open(folder);
        if (!isAnswered) away.mock.setDefault({ error: NO_ANSWER });
        await away.sendPrompt(RULE);
        const file = String((await away.getState()).sessionFile);
        await close();
        mkdirSync(join(folder, ".git"));
        await stack.restartHost();
        await awaitStore(stack, checkout);
        expect(projectsOf(RULE)).toEqual([]);

        await (await open(folder, file)).sendPrompt(NEXT);
        const ofFolder = await stored(NEXT);
        expect([ofCheckout.length, ofFolder.length]).toEqual([1, 1]);
        expect(ofFolder).not.toEqual(ofCheckout);
        // The session's end settles what was still on its way.
        await close();
        const told = shown.filter((text) => text.startsWith("Not all that you typed in"));
        return { rule: projectsOf(RULE), ofCheckout, told, refused: refusedIn(checkout) };
    } finally {
        await close();
        await stack.stop();
        rmSync(env.baseDir, { recursive: true, force: true });
    }
}

describe.skipIf(!(rust.ok && pi.ok))("a rule typed in a Pi session while no daemon ran", () => {
    it("is kept for the project in which it was typed where the model gave no answer to it, or for none with a word on that", async () => {
        const { rule, ofCheckout, told, refused } = await typedWithNoDaemon(false);
        // A daemon that has given the session to the folder refuses the rule.
        expect([rule, told]).toEqual(told.length === 0 ? [ofCheckout, []] : [[], [refused]]);
    }, 600_000);

    it("is kept for no project where the folder's keeps the answer to it, and its user is told once", async () => {
        const { rule, told, refused } = await typedWithNoDaemon(true);
        expect([rule, told]).toEqual([[], [refused]]);
    }, 600_000);
});

describe.skipIf((rust.ok && pi.ok) || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "typed where, Pi prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
        });
    },
);
