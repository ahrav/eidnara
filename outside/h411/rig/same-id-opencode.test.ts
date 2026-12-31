// same-id-opencode.test.ts: seat h411's run of one tool-call id delivered twice by a real OpenCode. The Pi file's
// twin (same-id-pi.test.ts): a real `opencode serve` with the plugin's built bundle from the checkout, the suite's
// mock provider and the fixture daemon. The scripted model calls `eidnara_memory`:
//   turn 1  create                          (tool-call id toolu_h411_setup)
//   turn 2  revise of that memory           (tool-call id toolu_h411_same); it takes effect
//   then    another hand revises what turn 2 wrote: the plugins' tool body as Pi, another session (tool.ts)
//   turn 3  the revise of turn 2 again, same arguments, same tool-call id toolu_h411_same
//   turn 4  where turn 3's answer says "To change it, revise <id>": that revise with the same words
// It prints each tool result as the session's own messages hold it (the last tool part of the call id), and the
// rows of `decisions` that hold the call's word and the other hand's word (all|live). It asserts nothing about
// which answer is right.
//
// Run from packages/e2e-tests, with the plugin bundles built and TMPDIR a directory of the seat's own:
//   TMPDIR=$S/e bun test ~/research/outside/rig/same-id-opencode.test.ts
import { Database } from "bun:sqlite";
import { describe, it } from "bun:test";
import { realpathSync } from "node:fs";
import { join } from "node:path";

const REPO = "/data/tsw/checkout";
const E2E = `${REPO}/packages/e2e-tests/src`;
const RIG = `${process.env.HOME_OF_SEAT}/research/outside/rig`;
const { RustTestHarness } = await import(`${E2E}/rust-harness.ts`);
const { buildDirectHostFixture, HermeticHostStack } = await import(
    `${E2E}/rust-runner/hermetic-host.ts`
);
const { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } = await import(
    `${E2E}/scripted-tool-call.ts`
);

const [W, B, M] = ["sameidwo", "sameidbo", "sameidmo"];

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

type Harness = Awaited<ReturnType<typeof RustTestHarness.createWithHost>>;
interface ToolPart {
    type?: string;
    tool?: string;
    callID?: string;
    state?: { status?: string; output?: string; error?: string };
}
/** One OpenCode turn in which the mock provider calls `eidnara_memory` once with `input` under `callId`; the tool's result as the last tool part of that call id in the session's messages holds it. */
async function turn(
    h: Harness,
    sessionId: string,
    callId: string,
    input: Record<string, unknown>,
): Promise<string> {
    let published = false;
    h.resetMock();
    h.mock.addMatcher((body: unknown) => {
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
    h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    await h.sendPrompt(sessionId, "Run eidnara_memory.");
    const messages = (await h.listMessages(sessionId)) as { parts?: ToolPart[] }[];
    const parts = messages
        .flatMap((message) => message.parts ?? [])
        .filter((part) => part.type === "tool" && part.callID === callId);
    const last = parts.at(-1);
    if (!last) return `no tool part of ${callId} in the session's messages`;
    const text = last.state?.output ?? last.state?.error ?? JSON.stringify(last.state);
    return `[callID ${callId}, ${parts.length} tool part(s) of it in the session, status ${last.state?.status}] ${text}`;
}
const short = (text: string) => text.replace(/"served":.*?"objects"/, '"objects"');
const idOf = (text: string) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(text)?.[1];

describe("one tool-call id delivered twice, in a real harness", () => {
    it("OpenCode", async () => {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000 },
            async (env: { dataDir: string }) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                }),
        );
        try {
            const dataDir = h.env.dataDir as string;
            const sessionId = await h.createSession();
            const say = (label: string, text: string) => console.log(`H411 ${label}: ${short(text)}`);
            const count = (label: string) =>
                console.log(
                    `H411 rows behind ${label}: the call's word ${rows(dataDir, W)}, the other hand's ${rows(dataDir, M)}`,
                );
            const setup = await turn(h, sessionId, "toolu_h411_setup", {
                action: "create",
                category: "CONSTRAINTS",
                content: `${B} the gate opens at five`,
            });
            say("turn 1 (create)", setup);
            const revise = {
                action: "revise",
                objectId: idOf(setup),
                content: `${W} the gate opens at six`,
            };
            const first = await turn(h, sessionId, "toolu_h411_same", revise);
            say("turn 2 (revise, tool-call id toolu_h411_same)", first);
            count("turn 2");
            const other = Bun.spawnSync(
                [
                    "bun",
                    `${RIG}/tool.ts`,
                    h.host.connectionFile as string,
                    "pi",
                    "-",
                    JSON.stringify([
                        {
                            project: realpathSync(h.env.workdir as string),
                            session: "ses-other-hand",
                            kind: "memory",
                            toolCallId: "m1",
                            action: "revise",
                            args: { objectId: idOf(first), content: `${M} the gate opens at seven` },
                        },
                    ]),
                ],
                {
                    env: {
                        PATH: process.env.PATH ?? "",
                        HOME: h.env.baseDir as string,
                        H411_PLUGIN_SRC: `${REPO}/packages/opencode-plugin/src`,
                    },
                    stdout: "pipe",
                    stderr: "pipe",
                },
            );
            say(
                "the other hand (the tool body as Pi, another session)",
                other.stdout.toString().trim() || other.stderr.toString().slice(-300),
            );
            count("the other hand");
            const again = await turn(h, sessionId, "toolu_h411_same", revise);
            say("turn 3 (the same revise, the same tool-call id)", again);
            count("turn 3");
            const advised = /To change it, revise (mem_[0-9a-f]{32})/.exec(again)?.[1];
            if (advised !== undefined) {
                const follow = await turn(h, sessionId, "toolu_h411_follow", {
                    ...revise,
                    objectId: advised,
                });
                say(`turn 4 (the advice followed: revise ${advised})`, follow);
                count("turn 4");
            }
        } finally {
            await h.dispose();
        }
    }, 600_000);
});
