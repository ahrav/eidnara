#!/usr/bin/env bun
/**
 * roads2.ts (seat h439): the advice of the list followed. One project with a real Pi session behind it, so that `eidnara projects` has a line with a path,
 * a `directory` word and a `waiting` count, read behind a typed rule, a waiting message, a delete of the project's
 * memory and a move of the project's folder. It stands on the pieces of `packages/e2e-tests/scripts/typed-walk.ts`:
 * the pinned Pi, the scripted model peer and the fixture daemon (`direct_host_fixture`), from a data root of its own.
 *
 * Run it as a copy in `packages/e2e-tests/scripts/`, from `packages/e2e-tests`, with TMPDIR set to a short directory of
 * the run and S to the seat's scratch directory. The list is read by the installed command line (`$S/i`), the
 * operator's lines by `target/debug/eidnara-host`, the build that the fixture's own walks use beside it.
 */

import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, renameSync } from "node:fs";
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
import { type Rule, scriptedCaptures, shownAs, storedStatements } from "../src/standing-rules";
import { isolate } from "./pair-memory";

const S = process.env.S ?? "";
if (!S) throw new Error("S must name the seat's scratch directory");
const LOG = process.env.ROADS_LOG ?? join(S, "out", "roads2.log");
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
        const released = Promise.withResolvers<void>();
        let asked = false;
        live.holds = ({ caller, request }) => {
            if (caller !== "memory_capture" || !(request?.lastUser ?? "").includes(R2.typed)) return undefined;
            asked = true;
            return released.promise;
        };
        await talk.prompt(R2.typed);
        await until("the second rule's extraction asked", () => asked);
        await talk.close();
        list("Q01 one rule stored, a second typed and held at the model, the Pi session closed");
        show("Q01");

        const moved = `${place}-moved`;
        renameSync(place, moved);
        hide.unshift([moved, "$W-moved"]);
        list("Q02 the project's folder was moved to $W-moved while two messages wait");

        // The advice of the list's last line, followed: a Pi session elsewhere types the drop for every project.
        const elsewhere = piTalk(product.peers, { ...pi, workdir: moved }, host);
        await elsewhere.open();
        list("Q03 a Pi session is open in $W-moved and nothing was typed");
        const typed = async (text: string) => {
            const before = elsewhere.notices.length;
            await elsewhere.client().sendCommand("prompt", { message: text }, { timeoutMs: 60_000 });
            await new Promise((done) => setTimeout(done, 3_000));
            let shown = elsewhere.notices.slice(before).join("\n---\n");
            for (const [from, to] of hide) shown = shown.split(from).join(to);
            say(`## typed in Pi at $W-moved\n> ${text}\nshown: ${shown}\nat: ${new Date().toISOString()}\n`);
        };
        await typed("/eidnara-memory-mark drop-waiting all --yes");
        list("Q04 behind the drop for every project, typed in the session at $W-moved");
        await elsewhere.close();

        live.holds = undefined;
        released.resolve();
        await new Promise((done) => setTimeout(done, 8_000));
        list("Q05 the held answer was released 8 s ago");
        mkdirSync(place);
        show("Q06 an empty directory at the old path");
        host_("Q06 delete at the old path", ["workspace", "delete-memory", "--workspace", "any", "--directory", place, "--operator", "opr-h439"]);
        Bun.spawnSync(["rmdir", place]);
        list("Q07 behind the delete at the old path, the empty directory removed again");
    } finally {
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
