/**
 * Where a rule goes that a person typed in a folder of a checkout while no daemon ran, once the folder is a repository of
 * its own (#1324): to the checkout's project, in which it was typed, or nowhere, and she is told that; what is typed in the
 * session from then on goes to the folder's. Which of the two is the daemon's word: one that has given the session to the
 * folder refuses the rule. A plugin that hands in everything of a session at the root of the day fails, and so does one that
 * says nothing of a refusal.
 */
import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { shownFilePath } from "../../opencode-plugin/src/config/schema/eidnara";
import { waitFor } from "../src/harness-primitives";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { captureConfig } from "../src/statement-roads";

const prereqs = RustTestHarness.detectPrereqs();

/** The toasts that the OpenCode server at `url` shows from now on, until `signal` ends the reading. */
async function toastsOf(url: string, signal: AbortSignal): Promise<string[]> {
    const shown: string[] = [];
    const { body } = await fetch(`${url}/global/event`, { signal });
    const read = async (): Promise<void> => {
        let text = "";
        for await (const chunk of (body ?? new ReadableStream()).pipeThrough(
            new TextDecoderStream(),
        )) {
            const lines = `${text}${chunk}`.split("\n");
            text = lines.pop() ?? "";
            for (const line of lines.filter((line) => line.startsWith("data: "))) {
                const { payload } = JSON.parse(line.slice(6));
                if (payload?.type === "tui.toast.show") shown.push(payload.properties.message);
            }
        }
    };
    void read().catch(() => undefined);
    return shown;
}
const RULE = "Name every temporary file with the prefix zq17.";
const NEXT = "Begin every branch with hx42.";
const CONTROL = "Write every changelog entry under the heading kp93.";
/** No terminal shows the session here, so each is told, of another one. */
const refusedIn = (path: string): string => {
    const checkout = shownFilePath(path, 1_000);
    return `Not all that you typed in ${checkout} is in that project's memory: Eidnara took that session for another folder, or under another name than the one it has now, or under none, before it had stored it. Type it in ${checkout} in a new session if it should hold.`;
};

describe.skipIf(!prereqs.ok)("a rule typed in an OpenCode session while no daemon ran", () => {
    it("is kept for the project in which it was typed or for none, with a word on that, and the next words for the folder's own", async () => {
        const config = captureConfig(`mock-anthropic/${MOCK_MODEL_ID}`);
        const h = await RustTestHarness.createWithHost(
            { eidnaraConfig: config.plugin },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: config.daemon,
                }),
        );
        const reading = new AbortController();
        const projectsOf = (text: string): string[] => {
            const db = new Database(join(h.env.dataDir, "eidnara", "context", "store.db"), {
                readonly: true,
            });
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
                () => h.diagnosticLog().slice(-6_000),
            );
        try {
            const checkout = h.env.workdir;
            const folder = join(checkout, "app");
            mkdirSync(join(checkout, ".git"), { recursive: true });
            mkdirSync(folder);
            await awaitStore(h.host, checkout);
            await h.sendPrompt(await h.createSession(), CONTROL);
            const ofCheckout = await stored(CONTROL);
            expect(ofCheckout).toHaveLength(1);

            const session = await h.createSession(folder);
            await h.host.crashHost();
            await h.sendPrompt(session, RULE);
            await h.opencode.kill();
            mkdirSync(join(folder, ".git"));
            await h.host.restartHost();
            await awaitStore(h.host, checkout);
            expect(projectsOf(RULE)).toEqual([]);
            await h.restart({ eidnaraConfig: config.plugin });
            const toasts = await toastsOf(h.opencode.url, reading.signal);
            await h.sendPrompt(session, NEXT);

            const ofFolder = await stored(NEXT);
            expect(ofFolder).toHaveLength(1);
            expect(ofFolder).not.toEqual(ofCheckout);
            const told = () =>
                toasts.filter((text) => text.startsWith("Not all that you typed in"));
            await waitFor(
                "the rule in a project, or a word on it",
                () => projectsOf(RULE).length + told().length > 0 || undefined,
                30_000,
                () => h.diagnosticLog().slice(-6_000),
            );
            expect([projectsOf(RULE), told()]).toEqual(
                told().length === 0 ? [ofCheckout, []] : [[], [refusedIn(realpathSync(checkout))]],
            );
        } finally {
            reading.abort();
            await h.dispose();
        }
    }, 600_000);
});
