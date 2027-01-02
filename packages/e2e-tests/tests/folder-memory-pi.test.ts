/**
 * What a plain folder kept, in a Pi that is started there once a checkout stands above it, against the real daemon. It
 * rejects a Pi that reads it before the user's own file names the folder, one that says nothing of it, as the one before
 * #1324, one that then goes by one of the two memories alone, and one that gives the folder's to a session at the root.
 */
import { describe, expect, it } from "bun:test";
import { mkdirSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { DAEMON_CONFIG } from "../src/memory-epoch-binding";
import { createdId } from "../src/memory-tool-results";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore, memoryId, textOf } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const CATEGORY = "PROJECT_RULES";
/** A rule of the folder and one of the checkout, and for each a note that is for the search alone. */
const FOLDERS = { rule: "Moor the barge at the north quay.", note: "The quay crane is red." };
const OWN = " (kept for this folder alone)";
const CHECKOUTS = { rule: "Paint the hull in March.", note: "The quay lamp is green." };

describe.skipIf(!(rust.ok && pi.ok))(
    "Pi in a folder that kept memories before a checkout stood above it",
    () => {
        it("is told of them, and given them beside the checkout's once the user names the folder", async () => {
            const env = createPiIsolatedEnv();
            const dataDir = join(env.baseDir, "host");
            mkdirSync(dataDir);
            const root = join(realpathSync(env.workdir), "grown");
            const folder = join(root, "services", "api");
            mkdirSync(folder, { recursive: true });
            const fixtureBin = await buildDirectHostFixture();
            // The daemon's file and Pi's hold the same word, and each start of one of the two reads it anew.
            const memory: { auto_capture: boolean; beside_checkout?: string[] } = {
                ...DAEMON_CONFIG.memory,
            };
            const daemonConfig = { memory };
            const stack = await HermeticHostStack.start({ dataDir, fixtureBin, daemonConfig });
            /** Runs `act` in a Pi that is started in `directory`. */
            const inPi = async <T>(
                directory: string,
                act: (h: PiTestHarness) => Promise<T>,
            ): Promise<T> => {
                const h = await PiTestHarness.create({
                    env: { ...env, workdir: directory },
                    eidnaraConfig: { host: { connection_file: stack.connectionFile }, memory },
                });
                try {
                    return await act(h);
                } finally {
                    await h.dispose();
                }
            };
            const keep = (directory: string, { rule, note }: typeof FOLDERS) =>
                inPi(directory, async (h) => {
                    const input = { action: "create", content: note, category: CATEGORY };
                    const anchor = createdId(
                        await runScriptedPiToolCall(h, "eidnara_memory", input),
                    );
                    const admitted = await stack.memorySeed(anchor, memoryId(rule), CATEGORY, rule);
                    expect(admitted.visibility).toBe("automatic");
                });
            /** The lines of the block that a new session in `directory` is given, and what its search for `quay` answers. */
            const given = (directory: string) =>
                inPi(directory, async (h) => {
                    h.mock.reset();
                    h.mock.setDefault({ text: "answered" });
                    await h.sendPrompt("What comes next?");
                    const block = textOf(h.mock.requests()[0]?.body.messages?.[0]);
                    const search = await runScriptedPiToolCall(h, "eidnara_search", {
                        query: "quay",
                    });
                    return { block, search, notices: h.notices.join("\n") };
                });
            try {
                await awaitStore(stack, env.workdir);
                await keep(folder, FOLDERS);
                mkdirSync(join(root, ".git"));
                await keep(root, CHECKOUTS);

                const line = (rule: string, mark = "") => `\n${memoryId(rule)}${mark}: ${rule}\n`;
                const unnamed = await given(folder);
                expect(unnamed.block).toContain(line(CHECKOUTS.rule));
                for (const text of [FOLDERS.rule, FOLDERS.note, OWN])
                    expect(unnamed.block + unnamed.search).not.toContain(text);
                expect(unnamed.notices).toContain(
                    "Eidnara also keeps memories from before for this folder alone, and this session is not given them.",
                );

                memory.beside_checkout = [folder];
                await stack.restartHost();
                await awaitStore(stack, env.workdir);
                const inFolder = await given(folder);
                const atRoot = await given(root);
                expect(inFolder.notices).toContain(
                    "What Eidnara keeps for this folder alone is given beside the checkout's memory.",
                );
                expect(atRoot.notices).not.toContain("this folder alone");
                expect(inFolder.block).toContain(line(CHECKOUTS.rule));
                expect(inFolder.block).toContain(line(FOLDERS.rule, OWN));
                expect(atRoot.block).toContain(line(CHECKOUTS.rule));
                const found = inFolder.search.split("\n\n").slice(-3);
                expect(found.map((part) => part.includes(OWN))).toEqual([false, true, true]);
                for (const [at, text] of [CHECKOUTS.note, FOLDERS.rule, FOLDERS.note].entries())
                    expect(found[at]).toEndWith(text);
                for (const text of [FOLDERS.rule, FOLDERS.note, OWN])
                    expect(atRoot.block + atRoot.search).not.toContain(text);
            } finally {
                await stack.stop();
                rmSync(env.baseDir, { recursive: true, force: true });
            }
        }, 600_000);
    },
);
