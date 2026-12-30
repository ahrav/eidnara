#!/usr/bin/env bun
/**
 * Outside seat h359 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The slips beside the README's first way of sharing, in Pi: the name taken out of the file while
 * the session stays open, then a reload inside that session, then a new session; and what `--yes` shows.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H359_OUT=<file> bun scripts/outside-h359-slips.ts
 */

import {
    appendFileSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { waitFor } from "../src/harness-primitives";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import {
    memoryBlock,
    type Rule,
    requestsFor,
    scriptedCaptures,
    storedRows,
} from "../src/standing-rules";

const OUT = process.env.H359_OUT ?? join(tmpdir(), "h359-slips.md");
const rule = (text: string): Rule => ({ typed: text, quote: text, stated: text });
const S0 = rule("Write commit subjects in the imperative, marked dorv31.");
const S1 = rule("Keep release notes under the heading wenk52.");
const S2 = rule("Tag every draft document with the word yulp73.");
const S3 = rule("Sort the import lines by length, marked hask94.");
const S4 = rule("Number the figures of every report from fenn65.");
const ALL = [S0, S1, S2, S3, S4];
const RELOADER = `export default (pi) =>
    pi.registerCommand("test-reload", { description: "Reloads", handler: (_args, ctx) => ctx.reload() });
`;

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const section = (title: string): void => {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
};
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

type PiTalk = ReturnType<typeof piTalk>;

/** Everything that Pi sends for `line` but the model's stream, until nothing has come for `quietMs`. */
async function shown(
    talk: PiTalk,
    line: string,
    quietMs = 2_000,
    firstMs = 20_000,
): Promise<string> {
    const got: string[] = [];
    let last = 0;
    const stop = talk.client().onEvent((event) => {
        const kind = String(event.type);
        if (kind === "extension_ui_request") {
            const method = String(event.method);
            if (method === "setWidget" || method === "setTitle") return;
            if (method === "setStatus") {
                got.push(
                    `[setStatus] ${JSON.stringify({ ...event, id: undefined, type: undefined })}`,
                );
                return;
            }
            got.push(`[${method}] ${String(event.message ?? event.title ?? "")}`);
        } else if (kind === "message_end" || kind === "message_start") {
            const message = event.message as
                | { role?: string; customType?: string; content?: unknown }
                | undefined;
            if (message?.role === "assistant" || message?.role === "user") return;
            if (kind === "message_start") return;
            got.push(
                `[entry ${String(message?.role)} ${String(message?.customType ?? "")}] ${JSON.stringify(message?.content).slice(0, 4_000)}`,
            );
        } else return;
        last = Date.now();
    });
    const began = Date.now();
    void talk
        .client()
        .sendCommand("prompt", { message: line })
        .catch(() => undefined);
    while (Date.now() - began < firstMs) {
        await Bun.sleep(100);
        if (got.length > 0 && Date.now() - last > quietMs) break;
    }
    stop();
    return got.join("\n---\n") || "(nothing was shown)";
}

async function main(): Promise<void> {
    writeFileSync(OUT, `# h359 slips, Pi, ${new Date().toISOString()}\n`);
    const product = await startBedrockProduct();
    const { live } = product.peers;
    live.says = (caller, { lastUser }) =>
        caller === "memory_capture" ? captureAnswer(lastUser, scriptedCaptures(ALL)) : undefined;
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359s-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const project = join(hostRoot, "proj");
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    await awaitStore(host, project);
    const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
    noteFixtureRoot(env.baseDir);
    writeFileSync(join(env.agentDir, "extensions", "reloader.ts"), RELOADER);
    const command = PI_CLI === null ? {} : { command: PI_CLI };
    const aun = piTalk(product.peers, env, host, { ...command, principal: "aun" });
    const file = join(env.configDir, "eidnara", "eidnara.jsonc");
    const nameOut = (): void => {
        const { principal: _taken, ...rest } = JSON.parse(readFileSync(file, "utf8"));
        writeFileSync(file, JSON.stringify(rest));
    };
    const nameIn = (): void =>
        writeFileSync(
            file,
            JSON.stringify({ ...JSON.parse(readFileSync(file, "utf8")), principal: "aun" }),
        );
    const sessionId = async (): Promise<string> =>
        String(
            (await aun.client().sendCommand<{ sessionId?: string }>("get_state")).data?.sessionId,
        );
    const drained = async (principal: string | undefined): Promise<string> => {
        const id = await sessionId();
        const identity = {
            project_root: project,
            harness: "pi",
            session: id,
            ...(principal ? { principal } : {}),
        };
        let seen = "";
        await waitFor(
            "the queue",
            async () => {
                const status = await host.contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: id,
                });
                seen = JSON.stringify(status);
                return status.pending === 0 ? status : undefined;
            },
            60_000,
            aun.diagnostics,
        ).catch((error) => {
            seen = `${seen} (${String(error).slice(0, 300)})`;
        });
        await Bun.sleep(1_000);
        return seen;
    };
    const whose = async (): Promise<string> => {
        const id = await sessionId();
        const lines: string[] = [];
        for (const principal of ["aun", undefined]) {
            const identity = {
                project_root: project,
                harness: "pi",
                session: `probe-${principal ?? "none"}`,
                ...(principal ? { principal } : {}),
            };
            const rows = await storedRows(host, identity).catch((error) => [
                { id: "(refused)", summary: String(error).slice(0, 200), visibility: "" },
            ]);
            lines.push(
                `a route of ${principal ?? "no name"} reads: ${rows.map(({ id: row, summary }) => `${row.slice(0, 12)} ${summary}`).join(" | ") || "(nothing)"}`,
            );
        }
        return `${lines.join("\n")}\n(session ${id})`;
    };
    const say = async (text: string): Promise<string> => {
        const before = aun.notices.length;
        const footer: string[] = [];
        const stop = aun.client().onEvent((event) => {
            if (event.type === "extension_ui_request" && event.method === "setStatus")
                footer.push(
                    JSON.stringify({ ...event, id: undefined, type: undefined, method: undefined }),
                );
        });
        await aun.prompt(text);
        const [request] = requestsFor(aun.peer, text).slice(-1);
        await Bun.sleep(2_500);
        stop();
        const told = aun.notices.slice(before).join("\n---\n") || "(no notice)";
        return `notices while it was typed and answered: ${told}\nthe footer's status line, each change: ${footer.join(" | ") || "(no change)"}\nblock of its request: ${request ? memoryBlock(request) || "(no block)" : "(no request)"}`;
    };

    try {
        section("1: aun, under her name, opens a session and types S0");
        await aun.open();
        verbatim("typed S0", await say(S0.typed));
        verbatim("the queue", await drained("aun"));
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim("the store", await whose());

        section("2: she takes the name out of the file and types S1 in the session that is open");
        nameOut();
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim("typed S1", await say(S1.typed));
        verbatim("the queue", await drained("aun"));
        verbatim("the store", await whose());

        section("3: she reloads inside that session (/reload), the name still out, and types S2");
        verbatim("/test-reload", await shown(aun, "/test-reload", 3_000, 15_000));
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim("typed S2", await say(S2.typed));
        verbatim("the queue, read as no name", await drained(undefined));
        verbatim("the queue, read as aun", await drained("aun"));
        verbatim("/eidnara-status, behind S2", await shown(aun, "/eidnara-status"));
        verbatim("the store", await whose());

        section("4: the README's way: a new session (/new) with the name out, and S3");
        await aun.client().sendCommand("new_session");
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim("typed S3", await say(S3.typed));
        verbatim("the queue", await drained(undefined));
        verbatim(
            "/eidnara-memory-mark list, in the session with no name",
            await shown(aun, "/eidnara-memory-mark list"),
        );
        verbatim("the store", await whose());

        section(
            "5: she puts the name back and reloads inside the session that has no name, then types S0 again",
        );
        nameIn();
        verbatim("/test-reload", await shown(aun, "/test-reload", 3_000, 15_000));
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim("typed S0 again", await say(S0.typed));
        verbatim("the queue, read as aun", await drained("aun"));
        verbatim("the queue, read as no name", await drained(undefined));
        verbatim("/eidnara-status, behind it", await shown(aun, "/eidnara-status"));

        section("6: a new session under her name: the list, and a mark on her own S0 with --yes");
        await aun.client().sendCommand("new_session");
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        const list = await shown(aun, "/eidnara-memory-mark list");
        verbatim("/eidnara-memory-mark list", list);
        const page2 = await shown(aun, "/eidnara-memory-mark list 2");
        verbatim("/eidnara-memory-mark list 2", page2);
        const [, own] = /^- (\S+)\n {2}[^\n]*yours[^\n]*dorv31/m.exec(`${list}\n${page2}`) ?? [];
        if (own !== undefined) {
            verbatim(
                `/eidnara-memory-mark mark_stale ${own} --yes`,
                await shown(aun, `/eidnara-memory-mark mark_stale ${own} --yes`),
            );
            verbatim(
                `/eidnara-memory-mark show ${own}`,
                await shown(aun, `/eidnara-memory-mark show ${own}`),
            );
        }
        verbatim("the store", await whose());
        section(
            "7: a new session under her name is given her block; then the name out and a reload inside it",
        );
        await aun.client().sendCommand("new_session");
        verbatim(
            "a first question, under her name",
            await say("What is left to do here? (7, named)"),
        );
        nameOut();
        verbatim("/test-reload", await shown(aun, "/test-reload", 3_000, 15_000));
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim(
            "a second question, the name out",
            await say("And what comes after that? (7, name out)"),
        );
        verbatim("typed S4", await say(S4.typed));
        verbatim("the queue, read as no name", await drained(undefined));
        verbatim("/eidnara-status, behind S4", await shown(aun, "/eidnara-status"));
        verbatim("the store", await whose());

        section("8: the name back and a reload inside the same session");
        nameIn();
        verbatim("/test-reload", await shown(aun, "/test-reload", 3_000, 15_000));
        verbatim("/eidnara-status", await shown(aun, "/eidnara-status"));
        verbatim("a third question, the name back", await say("And what is last? (8, name back)"));
        verbatim("the store", await whose());
        section("done");
    } catch (error) {
        out(`\nERROR: ${String(error instanceof Error ? error.stack : error).slice(0, 6_000)}\n`);
        throw error;
    } finally {
        await aun.close().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
