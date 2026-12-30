/**
 * Outside seat h383 (use, usability): a mark that a named person types on a memory of the project's which the memory
 * tool wrote. It stands on the seat's own branch and belongs to no pull request.
 *
 * The README's Configuration says of a session that names a person: "a mark on one of the project's says before you
 * confirm that it holds for all of them", and the list of such a session ends with "Take one out of the block. You
 * confirm it first, and it stays listed here". The repository's own test of that sentence
 * (`named-session-pi.test.ts`) marks a rule that capture approved for the block. A memory that the agent wrote with
 * `eidnara_memory` for the project is no such rule: a `mark_stale` changes no surface that serves it, so the command
 * asks nothing, writes the mark for every session of the project, and says whom it reaches behind the receipt.
 *
 * Real Pi in RPC mode over the fixture daemon; the note is written by the plugin's own tool body in Alice's name.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    disconnectKernelTransports,
    kernelClientResolver,
} from "@eidnara/opencode/hooks/context/kernel-transport";
import { configurePrincipal } from "@eidnara/opencode/hooks/context/module-transport";
import { executeEidnaraMemory } from "@eidnara/opencode/tools/eidnara-memory/execute";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { createdId } from "../src/memory-tool-results";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok;

const NOTE = "The release branch of the heron service is named cut-monthly.";
const REACH =
    'This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.';

describe.skipIf(!active)("a named person's mark on a note of the project's", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let hostRoot: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;

    beforeAll(async () => {
        product = await startBedrockProduct();
        hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "eidnara-h383-"))));
        const dataDir = join(hostRoot, "data");
        mkdirSync(dataDir);
        env = createPiIsolatedEnv();
        noteFixtureRoot(env.baseDir);
        host = await product.startHost(dataDir, await buildDirectHostFixture());
    }, 600_000);

    afterAll(async () => {
        try {
            await talk?.close();
        } finally {
            disconnectKernelTransports();
            try {
                await host?.stop();
            } finally {
                await product?.stop();
            }
        }
        if (env) removeFixtureRoot(env.baseDir);
        if (hostRoot) removeFixtureRoot(hostRoot);
    });

    /**
     * What Pi shows first for `line`: the question of a dialog, a notice under Eidnara's heading, or an entry that the
     * extension writes into the session with that heading (`entry`, with the entry's text).
     */
    const firstShown = async (line: string): Promise<{ method: string; message: string }> => {
        if (!talk) throw new Error("nothing was started");
        const HEADING = "## Eidnara Memory";
        const isDialog = (event: { type?: unknown; method?: unknown; message?: unknown }) =>
            event.type === "extension_ui_request" &&
            (event.method === "confirm" ||
                (event.method === "notify" && String(event.message).startsWith(HEADING)));
        const shown = talk
            .client()
            .waitForEvent(
                (event) =>
                    isDialog(event) ||
                    (event.type !== "extension_ui_request" &&
                        JSON.stringify(event).includes(`${HEADING}: `)),
                { label: line },
            );
        void talk
            .client()
            .sendCommand("prompt", { message: line })
            .catch(() => undefined);
        const event = await shown;
        if (isDialog(event))
            return { method: String(event.method), message: String(event.message) };
        const text = JSON.stringify(event);
        const at = text.indexOf(HEADING);
        // The entry's text as its JSON holds it, from the heading to the quote that ends that string.
        let until = at;
        while (until < text.length && text[until] !== '"') until += text[until] === "\\" ? 2 : 1;
        return { method: "entry", message: JSON.parse(`"${text.slice(at, until)}"`) };
    };

    it("asks before it writes, and says in the question that the mark holds for every session of the project", async () => {
        if (!product || !env || !host) throw new Error("nothing was started");
        // Alice's agent writes a note for the project, as the README has a person share a rule with another named one.
        configurePrincipal({ name: "alice", file: "/h383/eidnara.jsonc", readAtMs: Date.now() });
        const alices = kernelClientResolver({ host: { connection_file: host.connectionFile } })({
            sessionId: "ses-alice",
            projectRoot: env.workdir,
        });
        let answer = "";
        for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(100)) {
            answer = await executeEidnaraMemory({
                client: alices,
                action: "create",
                args: { action: "create", content: NOTE, category: "NAMING", forProject: true },
                identity: { sessionId: "ses-alice", toolCallId: "call-h383-1" },
                actor: "agent:pi",
                disputeAdmitted: false,
            });
            if (answer.includes('"outcome"')) break;
        }
        expect(answer).toContain('"note":"Kept for the project and stored for search');
        const id = createdId(answer);

        // Bob opens Pi in the same project, sees the note as the project's, and types the mark with no `--yes`.
        talk = piTalk(product.peers, env, host, {
            ...(PI_CLI === null ? {} : { command: PI_CLI }),
            principal: "bob",
        });
        await talk.open();
        const list = await firstShown("/eidnara-memory-mark list");
        expect(list.message).toContain(`- ${id}\n`);
        expect(list.message).toContain(`the project's: ${NOTE}`);
        expect(list.message).toContain("You confirm it first");

        const shown = await firstShown(`/eidnara-memory-mark mark_stale ${id}`);
        // The README: "a mark on one of the project's says before you confirm that it holds for all of them".
        expect(shown, "what Pi showed first for the mark with no --yes").toEqual({
            method: "confirm",
            message: expect.stringContaining(REACH),
        });
    }, 300_000);
});
