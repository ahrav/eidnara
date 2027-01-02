/**
 * Outside seat h718 (attack, faults): the memory tool of a real OpenCode session, started in a subdirectory of a
 * checkout whose own file turns memory off, while the lookup of the checkout's `.git` fails. It stands on the seat's
 * own branch and belongs to no pull request. The setup follows start-directory-opencode.test.ts;
 * h718-git-lookup-pi.test.ts holds the same for Pi.
 *
 * The checkout's `.git` is a link into a directory of another place. While that directory may be searched the lookup
 * works; while its search permission is taken away it answers `EACCES`. No tracer is used. The plugin reads the
 * configuration when `opencode serve` loads it, so the server starts anew ahead of each session. The memory tool's
 * call is the scripted model's.
 */

import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { chmodSync, existsSync, mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";
import { MEMORY_DISABLED } from "../src/start-directory";

const active = RustTestHarness.detectPrereqs().ok && process.getuid?.() !== 0;

/** A made-up word that no other text of the store holds. */
const WORD = "saltmarshgimbal";
const CREATE = {
    action: "create",
    category: "PROJECT_RULES",
    content: `Rotate the ${WORD} token of the staging account on mondays.`,
};

describe.skipIf(!active)(
    "the memory tool of OpenCode below a checkout whose .git cannot be looked up",
    () => {
        it("stores nothing while the checkout's own file turns memory off", async () => {
            const h = await RustTestHarness.createWithHost(
                { modelContextLimit: 200_000 },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        daemonConfig: { memory: { auto_capture: false } },
                    }),
            );
            const checkout = h.env.workdir;
            const volume = join(dirname(checkout), "volume");

            /** `scope|live` of each row of the kernel store's decisions whose text holds the word. */
            function rows(): string[] {
                const file = join(h.env.dataDir, "eidnara/context/kernel/kernel.sqlite");
                if (!existsSync(file)) return [`no store at ${file}`];
                const store = new Database(file, { readonly: true });
                try {
                    const found = store
                        .query(
                            "select scope_id as scope, invalidated_commit_seq is null as live from decisions where cast(decision_payload as text) like ?",
                        )
                        .all(`%${WORD}%`) as { scope: string; live: number }[];
                    return found.map((row) => `${named(row.scope)}|${row.live}`);
                } finally {
                    store.close();
                }
            }

            /** The scope as the checkout's project, the subdirectory's or neither, by the SHA-256 of each path. */
            function named(scope: string): string {
                const of = (path: string) =>
                    `project:${new Bun.CryptoHasher("sha256").update(path).digest("hex")}`;
                if (scope === of(checkout)) return "the checkout's project";
                if (scope === of(join(checkout, "sub"))) return "the subdirectory's project";
                return scope;
            }

            /** A server started anew, a new session in the subdirectory, and the memory tool's answer to the create. */
            async function sessionCreates(): Promise<string> {
                await h.restart();
                const call = await runScriptedToolCall(
                    h,
                    await h.createSession(join(checkout, "sub")),
                    {
                        tool: "eidnara_memory",
                        input: CREATE,
                        prompt: "Record this workspace convention as project memory.",
                    },
                );
                return call.resultText.slice(0, 240);
            }

            try {
                await awaitStore(h.host, checkout);
                mkdirSync(join(volume, "gitdir"), { recursive: true });
                symlinkSync(join(volume, "gitdir"), join(checkout, ".git"));
                mkdirSync(join(checkout, "sub"), { recursive: true });
                mkdirSync(join(checkout, ".eidnara"), { recursive: true });
                writeFileSync(
                    join(checkout, ".eidnara/eidnara.jsonc"),
                    '{ "memory": { "enabled": false } }\n',
                );

                const open = await sessionCreates();
                console.log(`H718 OpenCode, the lookup works: ${open}`);
                console.log(`H718 OpenCode rows that hold the word: ${JSON.stringify(rows())}`);

                chmodSync(volume, 0o000);
                let closed: string;
                try {
                    closed = await sessionCreates();
                } finally {
                    chmodSync(volume, 0o755);
                }
                console.log(
                    `H718 OpenCode, the lookup of <checkout>/.git fails (EACCES): ${closed}`,
                );
                console.log(`H718 OpenCode rows that hold the word: ${JSON.stringify(rows())}`);

                const again = await sessionCreates();
                console.log(`H718 OpenCode, the lookup works again: ${again}`);
                console.log(`H718 OpenCode rows that hold the word: ${JSON.stringify(rows())}`);

                expect(open, "the control: memory is off by the checkout's file").toContain(
                    MEMORY_DISABLED,
                );
                expect(
                    rows(),
                    "a memory stands though the checkout's file turns memory off",
                ).toEqual([]);
                expect(closed).toContain(MEMORY_DISABLED);
            } finally {
                if (existsSync(volume)) chmodSync(volume, 0o755);
                await h.dispose();
            }
        }, 600_000);
    },
);
