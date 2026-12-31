#!/usr/bin/env bun
/**
 * roads3.ts (seat h439): an expired approach on the surfaces of a person. One project with a real Pi session behind it, so that `eidnara projects` has a line with a path,
 * a `directory` word and a `waiting` count, read behind a typed rule, a waiting message, a delete of the project's
 * memory and a move of the project's folder. It stands on the pieces of `packages/e2e-tests/scripts/typed-walk.ts`:
 * the pinned Pi, the scripted model peer and the fixture daemon (`direct_host_fixture`), from a data root of its own.
 *
 * Run it as a copy in `packages/e2e-tests/scripts/`, from `packages/e2e-tests`, with TMPDIR set to a short directory of
 * the run and S to the seat's scratch directory. The list is read by the installed command line (`$S/i`), the
 * operator's lines by `target/debug/eidnara-host`, the build that the fixture's own walks use beside it.
 */

import { appendFileSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { waitFor } from "../src/harness-primitives";
import { createIsolatedEnv } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor, type Rule, scriptedCaptures, shownAs, storedStatements } from "../src/standing-rules";
import { isolate } from "./pair-memory";

const S = process.env.S ?? "";
if (!S) throw new Error("S must name the seat's scratch directory");
const LOG = process.env.ROADS_LOG ?? join(S, "out", "roads3.log");
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const R1: Rule = {
    typed: "Name every temporary file with the prefix zq17.",
    quote: "Name every temporary file with the prefix zq17.",
    stated: "Name every temporary file with the prefix zq17.",
};
const R2: Rule = {
    typed: "Run the harbor tests before every push, zq29.",
    quote: "Run the harbor tests before every push, zq29.",
    stated: "Run the harbor tests before every push, zq29.",
};
const WAIT_MS = 180_000;

const say = (text: string) => {
    appendFileSync(LOG, `${text}\n`);
    console.log(text);
};

/** One line as an operator types it, with both streams and the status. */
function line(id: string, argv: string[], env: Record<string, string>, shown: string, hide: [string, string][]) {
    const run = Bun.spawnSync(argv, { env, stdout: "pipe", stderr: "pipe", timeout: 120_000 });
    let block = `## ${id}\n$ ${shown}\nstdout: ${run.stdout.toString().trimEnd()}\nstderr: ${run.stderr.toString().trimEnd()}\nexit: ${run.exitCode}   at: ${new Date().toISOString()}\n`;
    for (const [from, to] of hide) block = block.split(from).join(to);
    say(block);
    return run;
}

async function main(): Promise<void> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "rd-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    ensurePiInstall();
    isolate(own);
    const fixtureBin = resolve(await buildDirectHostFixture());
    const env = createIsolatedEnv();
    const place = env.workdir;
    const made = Bun.spawnSync(["git", "init", "--quiet", place], { env: { PATH: process.env.PATH ?? "" } });
    if (made.exitCode !== 0) throw new Error(`git init: ${made.stderr}`);
    const pi = { ...createPiIsolatedEnv(), workdir: place };
    const product = await startBedrockProduct();
    const { live } = product.peers;
    live.says = (caller, { lastUser }) =>
        caller === "memory_capture" ? captureAnswer(lastUser, scriptedCaptures([R1, R2])) : undefined;
    const host = await product.startHost(env.dataDir, fixtureBin);
    const hide: [string, string][] = [
        [place, "$W"],
        [dirname(place), "$B"],
        [S, "$S"],
    ];
    const cli = {
        HOME: join(S, "home"),
        XDG_CONFIG_HOME: join(S, "cfg-roads"),
        XDG_DATA_HOME: env.dataDir,
        PATH: `${join(S, "i/node_modules/.bin")}:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin`,
        TMPDIR: join(S, "t"),
        LANG: "C.UTF-8",
    };
    const op = { XDG_DATA_HOME: env.dataDir, PATH: "/usr/local/bin:/usr/bin:/bin", LANG: "C.UTF-8" };
    const list = (id: string) => {
        line(`${id} list`, ["eidnara", "projects"], cli, "eidnara projects", hide);
        line(`${id} list --json`, ["eidnara", "projects", "--json"], cli, "eidnara projects --json", hide);
    };
    const host_ = (id: string, args: string[]) =>
        line(id, [HOST_BIN, ...args], op, `host ${args.join(" ")}`, hide);
    const show = (id: string, dir = place) =>
        host_(`${id} show`, ["workspace", "show", "--workspace", "any", "--directory", dir]);
    try {
        await awaitStore(host, place);
        say(`# roads.ts at ${new Date().toISOString()}: data root ${env.dataDir.replace(dirname(place), "$B")}, project $W = ${place.replace(dirname(place), "$B")}`);
        const talk = piTalk(product.peers, pi, host);
        const until = (what: string, holds: () => boolean | Promise<boolean>) =>
            waitFor(what, async () => (await holds()) || undefined, WAIT_MS, talk.diagnostics);

        let id = await talk.open();
        const identity = () => ({ ...talk.identity(id), project_root: place });
        await talk.prompt(R1.typed);
        await until("the first rule stored", async () => (await storedStatements(host, identity())).has(shownAs(R1)));
        list("X01 one typed rule is stored");

        // Two approaches that the agent's memory tool would store as rejected, written by the README's seeding statement
        // into the same project: one whose expiry passed in 2023 and one with no expiry.
        writeFileSync(join(env.dataDir, "eidnara", "portable-seeding.marker"), "");
        const seed = (name: string, summary: string) => {
            const statement = {
                workspace: "any",
                directory: place,
                existing_project: true,
                write: { put: { name, memory: { category: "REJECTED_APPROACH", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
            };
            host_(`X02 seed ${name}`, ["gateway", "--seed", JSON.stringify(statement)]);
        };
        seed("exp-old", "Trigger: a temporary file of the harbor gate is stuck zqexp2\nRejected strategy: force the harbor gate\nRejection reason: it bent the hinge\nExpires at: 1700000000000");
        seed("exp-never", "Trigger: a temporary file of the harbor light is dim zqexp4\nRejected strategy: rewire the harbor light\nRejection reason: it blew the lamp");
        list("X03 two rejected approaches are seeded into the project, one expired in 2023");
        show("X03");

        const shownFor = async (text: string, heading: string): Promise<void> => {
            const shown = talk.client().waitForEvent(
                (event) => event.type === "extension_ui_request" && event.method === "notify" && String(event.message).startsWith(heading),
                { label: text, timeoutMs: 60_000 },
            );
            void talk.client().sendCommand("prompt", { message: text }).catch(() => undefined);
            let message = await shown.then((event) => String(event.message)).catch((error) => `no notice: ${error}`);
            for (const [from, to] of hide) message = message.split(from).join(to);
            say(`## typed in Pi at $W\n> ${text}\nshown:\n${message}\nat: ${new Date().toISOString()}\n`);
        };
        await shownFor("/eidnara-memory-mark list --all", "## Eidnara Memory");
        await shownFor("/eidnara-status", "## Eidnara Status");
        await talk.close();

        // What the next session's first request is given.
        id = await talk.open();
        const question = "What is left to do here?";
        await talk.prompt(question);
        const request = requestsFor(live, question).at(-1);
        say(`## the <project-memory> block of the next session's first request\n${request ? memoryBlock(request) : "no request was captured"}\nat: ${new Date().toISOString()}\n`);
        await shownFor("/eidnara-memory-mark list --all", "## Eidnara Memory");
        await talk.close();

        // The gateway's tool-free road: one Find of the project for a word that all three texts hold.
        const bind = { bind: { request_id: "b-1", versions: [1], workspace: "any", principal: "h439-host", host_session: "s-1", sources: ["memory"], operations: ["find", "read"], directory: place, existing_project: true } };
        const gateway = Bun.spawn([HOST_BIN, "gateway"], { env: op, stdin: "pipe", stdout: "pipe", stderr: "ignore" });
        gateway.stdin.write(`${JSON.stringify(bind)}\n`);
        await gateway.stdin.flush();
        const reader = gateway.stdout.getReader();
        let out = "";
        const lineOf = async (n: number): Promise<string> => {
            while (out.split("\n").length <= n) {
                const { value, done } = await reader.read();
                if (done) break;
                out += new TextDecoder().decode(value);
            }
            return out.split("\n")[n - 1] ?? "";
        };
        const handle = JSON.parse(await lineOf(1)).handle;
        gateway.stdin.write(`${JSON.stringify({ find: { request_id: "f-1", handle, query: "temporary", sources: ["memory"], limit: 32, deadline_ms: 5000 } })}\n`);
        await gateway.stdin.flush();
        const found = await lineOf(2);
        gateway.stdin.end();
        await gateway.exited;
        say(`## one Find of the project for "temporary" through a gateway\n${found}\nresults: ${JSON.parse(found).results?.length}\nat: ${new Date().toISOString()}\n`);

        host_("X05 archive", ["workspace", "archive", "--workspace", "any", "--directory", place, "--operator", "opr-h439"]);
        const file = join(S, "x", "roads3.mem");
        Bun.spawnSync(["rm", "-f", file]);
        host_("X05 export", ["workspace", "export", "--workspace", "any", "--directory", place, "--operator", "opr-h439", "--to", file]);
        host_("X05 restore", ["workspace", "restore", "--workspace", "any", "--directory", place, "--operator", "opr-h439"]);
        list("X06 at the end");
    } finally {
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
