// same-id-pi.test.ts: seat h411's run of one tool-call id delivered twice by a real Pi. After seat h249's
// harness-twice.test.ts: a real Pi in RPC mode with the plugin's built bundle from the checkout, the suite's mock
// provider and the fixture daemon. The scripted model calls `eidnara_memory`:
//   turn 1  create                          (tool-call id toolu_h411_setup)
//   turn 2  revise of that memory           (tool-call id toolu_h411_same); it takes effect
//   then    another hand revises what turn 2 wrote: the plugins' tool body as OpenCode, another session (tool.ts)
//   turn 3  the revise of turn 2 again, same arguments, same tool-call id toolu_h411_same
//   turn 4  where turn 3's answer says "To change it, revise <id>": that revise with the same words
// It prints each tool result as Pi's own events give it, and the rows of `decisions` that hold the call's word and
// the other hand's word (all|live). It asserts nothing about which answer is right: it runs once on a bundle built
// from the default branch's `execute.ts` and once on the seat's branch, and the requests quote both.
//
// Run from packages/e2e-tests (its bunfig and tsconfig), with the plugin bundles built and TMPDIR a directory of the
// seat's own:
//   TMPDIR=$S/e bun test ~/research/outside/rig/same-id-pi.test.ts
import { Database } from "bun:sqlite";
import { describe, it } from "bun:test";
import { mkdirSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";

const REPO = "/data/tsw/checkout";
const E2E = `${REPO}/packages/e2e-tests/src`;
const RIG = `${process.env.HOME_OF_SEAT}/research/outside/rig`;
const { PiTestHarness } = await import(`${E2E}/pi-harness.ts`);
const { awaitStore } = await import(`${E2E}/pi-runner/rust-fixture.ts`);
const { createPiIsolatedEnv } = await import(`${E2E}/pi-runner/spawn.ts`);
const { buildDirectHostFixture, HermeticHostStack } = await import(
    `${E2E}/rust-runner/hermetic-host.ts`
);
const { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } = await import(
    `${E2E}/scripted-tool-call.ts`
);

const [W, B, M] = ["sameidwq", "sameidbq", "sameidmq"];

function rows(dataDir: string, word: string): string {
    const store = new Database(join(dataDir, "eidnara/context/kernel/kernel.sqlite"), {
        readonly: true,
    });
    try {
        const row = store
            .query(
                "select count(*) as n, coalesce(sum(invalidated_commit_seq is null),0) as live from decisions where cast(decision_payload as text) like ?",
            )
            .get(`%${word}%`) as { n: number; live: number };
        return `${row.n}|${row.live}`;
    } finally {
        store.close();
    }
}

type Pi = InstanceType<typeof PiTestHarness>;
/** One Pi turn in which the mock provider calls `eidnara_memory` once with `input` under `callId`; the tool's result as Pi's events of the turn give it. */
async function turn(pi: Pi, callId: string, input: Record<string, unknown>): Promise<string> {
    let published = false;
    pi.mock.reset();
    pi.mock.addMatcher((body: unknown) => {
        if (published) return null;
        const name = publishedToolName(body, "eidnara_memory");
        if (!name) return null;
        published = true;
        return {
            content: [{ type: "tool_use", id: callId, name, input }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    pi.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const run = await pi.sendPrompt("Run eidnara_memory.");
    const ends = (run.events as Record<string, unknown>[]).filter(
        (event) => event.type === "tool_execution_end",
    );
    if (ends.length === 0) {
        const types = [...new Set((run.events as { type: string }[]).map((event) => event.type))];
        return `no tool_execution_end among ${types.join(",")}`;
    }
    return ends
        .map((event) => {
            const result = event.result as { content?: { text?: string }[] } | undefined;
            const text = result?.content?.map((part) => part.text ?? "").join("") ?? JSON.stringify(event);
            return `[toolCallId ${String(event.toolCallId)}${event.isError ? ", isError" : ""}] ${text}`;
        })
        .join(" ## ");
}
const short = (text: string) => text.replace(/\\?"served\\?":.*?\\?"objects\\?"/, '"objects"');
const idOf = (text: string) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(text)?.[1];

describe("one tool-call id delivered twice, in a real harness", () => {
    it("Pi", async () => {
        const env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
        });
        let pi: Pi | undefined;
        try {
            await awaitStore(stack, env.workdir);
            pi = await PiTestHarness.create({
                env,
                eidnaraConfig: { host: { connection_file: stack.connectionFile } },
            });
            const say = (label: string, text: string) => console.log(`H411 ${label}: ${short(text)}`);
            const count = (label: string) =>
                console.log(`H411 rows behind ${label}: the call's word ${rows(dataDir, W)}, the other hand's ${rows(dataDir, M)}`);
            const setup = await turn(pi, "toolu_h411_setup", {
                action: "create",
                category: "CONSTRAINTS",
                content: `${B} the gate opens at five`,
            });
            say("turn 1 (create)", setup);
            const target = idOf(setup);
            const revise = { action: "revise", objectId: target, content: `${W} the gate opens at six` };
            const first = await turn(pi, "toolu_h411_same", revise);
            say("turn 2 (revise, tool-call id toolu_h411_same)", first);
            count("turn 2");
            const written = idOf(first);
            const other = Bun.spawnSync(
                [
                    "bun",
                    `${RIG}/tool.ts`,
                    stack.connectionFile,
                    "opencode",
                    "-",
                    JSON.stringify([
                        {
                            project: realpathSync(env.workdir),
                            session: "ses-other-hand",
                            kind: "memory",
                            toolCallId: "m1",
                            action: "revise",
                            args: { objectId: written, content: `${M} the gate opens at seven` },
                        },
                    ]),
                ],
                {
                    env: {
                        PATH: process.env.PATH ?? "",
                        HOME: env.baseDir,
                        H411_PLUGIN_SRC: `${REPO}/packages/opencode-plugin/src`,
                    },
                    stdout: "pipe",
                    stderr: "pipe",
                },
            );
            say("the other hand (the tool body as OpenCode, another session)", other.stdout.toString().trim() || other.stderr.toString().slice(-300));
            count("the other hand");
            const again = await turn(pi, "toolu_h411_same", revise);
            say("turn 3 (the same revise, the same tool-call id)", again);
            count("turn 3");
            const advised = /To change it, revise (mem_[0-9a-f]{32})/.exec(again)?.[1];
            if (advised !== undefined) {
                const follow = await turn(pi, "toolu_h411_follow", { ...revise, objectId: advised });
                say(`turn 4 (the advice followed: revise ${advised})`, follow);
                count("turn 4");
            }
        } finally {
            await pi?.dispose();
            await stack.stop();
            rmSync(env.baseDir, { recursive: true, force: true });
        }
    }, 600_000);
});
