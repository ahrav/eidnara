#!/usr/bin/env bun
/**
 * Outside seat h405 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. A typed correction of an agent's note, in Pi: of a note of the project's by a second named
 * person, of a note of one's own by its person, and of a note of the project's by a session that names nobody. The
 * README (Configuration) says that a named person's correction "of a note that the agent wrote for the project, is kept
 * for you alone and leaves the old memory as it is". It writes down what the reading model is shown of the stored
 * memories, what each session is told, and what each reader's list holds behind it.
 *
 *     cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-correction.ts
 *
 * The extractor is scripted: for a message that holds a correcting sentence it quotes that sentence and names, under
 * `replaces`, the stored memory that holds the old value.
 */

import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { DEFAULT_SCRIPTED_TOOL_USAGE } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";
import { awaitCapture, captureConfig, ScriptedModel } from "../src/statement-roads";

const OUT = process.env.H405_OUT ?? join(tmpdir(), "h405-correction-pi.md");
const TURN = { timeoutMs: 180_000 };

/** A typed sentence, the mark of the stored memory that it corrects, and what the extractor quotes of it. */
const FIXES = [
    {
        typed: "The nightly build writes every log below the directory hz20 now, and no longer below hz02.",
        old: "hz02",
    },
    {
        typed: "Open every report for me in the viewer hz21 now, and no longer in hz01.",
        old: "hz01",
    },
    {
        typed: "The staging host of the project is named hz22 now, and no longer hz03.",
        old: "hz03",
    },
];

const lines: string[] = ["# Outside seat h405: a typed correction of an agent's note, in Pi", ""];
const say = (label: string, text: string) =>
    lines.push(`**${label}**`, "", "~~~text", text, "~~~", "");
const roots: string[] = [];
const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h405c-")));
roots.push(noteFixtureRoot(root));
const workdir = join(root, "work");
mkdirSync(workdir);
git(workdir, ["init", "-q"]);
const { plugin, daemon } = captureConfig("anthropic/claude-haiku-4-5");
const host = await HermeticHostStack.start({
    dataDir: join(root, "data"),
    fixtureBin: await buildDirectHostFixture(),
    startTimeoutMs: 120_000,
    daemonConfig: daemon,
});
const mock = new MockProvider();
const started: PiRpcClient[] = [];
try {
    await awaitStore(host, workdir);
    const { baseURL } = await mock.start();
    // Ahead of the lane's own extractor: the first matcher that answers a request is the one that counts.
    mock.addMatcher((body) => {
        const turns = (Array.isArray(body.messages) ? body.messages : []) as {
            role?: string;
            content?: unknown;
        }[];
        const last = turns.filter(({ role }) => role === "user").at(-1);
        const text =
            typeof last?.content === "string" ? last.content : JSON.stringify(last?.content ?? "");
        const plain =
            typeof last?.content === "string"
                ? last.content
                : ((last?.content as { text?: string }[] | undefined) ?? [])
                      .map((part) => part.text ?? "")
                      .join("");
        const at = plain.indexOf("{");
        if (at < 0 || !text.includes("existing_memories")) return null;
        let prompt: {
            messages?: { id: string; role: string; text: string }[];
            existing_memories?: Record<string, unknown>[];
        };
        try {
            prompt = JSON.parse(plain.slice(at));
        } catch {
            return null;
        }
        const messages = prompt.messages ?? [];
        const existing = prompt.existing_memories ?? [];
        const fix = FIXES.find(({ typed }) =>
            messages.some(({ text: said }) => said.includes(typed)),
        );
        if (!fix) return null;
        const target = existing.find(({ content }) => String(content).includes(fix.old));
        say(
            `the reading model is shown, beside the message \`${fix.typed}\`, these stored memories`,
            existing.map((memory) => JSON.stringify(memory)).join("\n") || "(none)",
        );
        const decisions = messages.map(({ id, role, text: said }) => ({
            message_id: id,
            memories: said.includes(fix.typed)
                ? [
                      {
                          category: "PROJECT_RULES",
                          content: fix.typed,
                          quote: fix.typed,
                          speaker: role === "user" ? "user" : undefined,
                          ...(target ? { replaces: target.id } : {}),
                      },
                  ]
                : [],
        }));
        say("the scripted extractor answers", JSON.stringify({ version: 1, decisions }));
        return {
            text: JSON.stringify({ version: 1, decisions }),
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    const model = new ScriptedModel([]);
    model.install(mock);
    const connection = { host: { connection_file: host.connectionFile } };
    const start = async (who: string, principal?: string) => {
        for (const earlier of started) await earlier.shutdown().catch(() => undefined);
        const env = { ...createPiIsolatedEnv(), workdir };
        roots.push(noteFixtureRoot(env.baseDir));
        const pi = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { ...plugin, ...(principal ? { principal } : {}), ...connection },
        });
        started.push(pi);
        await pi.start();
        const { data } = await pi.sendCommand<{ sessionId?: string }>("get_state");
        const id = String(data?.sessionId);
        const shown: string[] = [];
        pi.onEvent((event) => {
            const entry =
                event.type === "entry_appended"
                    ? (event.entry as { customType?: string; data?: { text?: string } })
                    : undefined;
            if (entry?.customType !== undefined && typeof entry.data?.text === "string")
                shown.push(`[entry ${entry.customType}] ${entry.data.text}`);
            if (
                event.type === "extension_ui_request" &&
                (event.method === "notify" || event.method === "confirm")
            )
                shown.push(`[${String(event.method)}] ${String(event.message)}`);
        });
        const session = {
            id,
            mock,
            async prompt(message: string) {
                const end = pi.waitForEvent(({ type }) => type === "agent_end", {
                    ...TURN,
                    label: message,
                });
                end.catch(() => undefined);
                requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                await end;
            },
        };
        const identity = {
            project_root: workdir,
            harness: "pi",
            session: id,
            ...(principal ? { principal } : {}),
        };
        return {
            async tool(label: string, name: string, input: Record<string, unknown>) {
                const answer = untagged(
                    await model.call(session, name, input).catch((error) => String(error)),
                );
                say(`${who}'s agent, ${label}: \`${name} ${JSON.stringify(input)}\``, answer);
            },
            /** Types a sentence, waits until capture has read it, and writes down what the session showed meanwhile. */
            async type(text: string) {
                const from = shown.length;
                await session.prompt(text);
                await awaitCapture(model, host, identity, session).catch((error) =>
                    shown.push(`(the wait on capture ended: ${String(error).slice(0, 300)})`),
                );
                await session.prompt("What is left to do here?");
                await Bun.sleep(2_000);
                const told = shown
                    .slice(from)
                    .filter((line) => !line.includes("Your configuration sends the calls"));
                say(
                    `${who} types \`${text}\`; what the session shows up to the end of the next turn`,
                    told.join("\n----\n") || "(nothing)",
                );
            },
            async list() {
                const from = shown.length;
                void pi
                    .sendCommand("prompt", { message: "/eidnara-memory-mark list" })
                    .catch(() => undefined);
                const until = Date.now() + 30_000;
                while (
                    Date.now() < until &&
                    !shown.slice(from).some((line) => line.includes("## Eidnara Memory"))
                )
                    await Bun.sleep(150);
                const list =
                    shown.slice(from).find((line) => line.includes("## Eidnara Memory")) ??
                    "(no list within 30 s)";
                say(
                    `${who} types \`/eidnara-memory-mark list\``,
                    list.split("\n\n").slice(0, 3).join("\n\n"),
                );
            },
        };
    };
    const create = (content: string, more: Record<string, unknown> = {}) => ({
        action: "create",
        category: "PROJECT_RULES",
        content,
        ...more,
    });

    lines.push("## 1. mirel's agent writes two notes for the project and one for her", "");
    const mirel = await start("mirel", "mirel");
    await mirel.tool(
        "for the project",
        "eidnara_memory",
        create("The nightly build writes every log below the directory hz02.", {
            forProject: true,
        }),
    );
    await mirel.tool(
        "for the project",
        "eidnara_memory",
        create("The staging host of the project is named hz03.", { forProject: true }),
    );
    await mirel.tool(
        "nothing said",
        "eidnara_memory",
        create("Open every report for me in the viewer hz01."),
    );

    lines.push("## 2. tovik types a correction of the first note of the project's", "");
    const tovik = await start("tovik", "tovik");
    await tovik.type(FIXES[0]?.typed ?? "");
    await tovik.list();

    lines.push("## 3. mirel looks, and types a correction of her own note", "");
    const again = await start("mirel", "mirel");
    await again.list();
    await again.type(FIXES[1]?.typed ?? "");
    await again.list();

    lines.push(
        "## 4. A session that names nobody types a correction of the second note of the project's",
        "",
    );
    const nobody = await start("nobody");
    await nobody.type(FIXES[2]?.typed ?? "");
    await nobody.list();

    lines.push("## 5. What each named person lists at the end", "");
    await (await start("tovik", "tovik")).list();
    await (await start("mirel", "mirel")).list();
} finally {
    writeFileSync(OUT, `${lines.join("\n")}\n`);
    try {
        for (const pi of started) await pi.shutdown().catch(() => undefined);
        await mock.stop();
    } finally {
        await host.stop();
    }
    for (const made of roots) removeFixtureRoot(made);
}
console.log(`written: ${OUT}`);
process.exit(0);
