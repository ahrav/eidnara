#!/usr/bin/env bun
/**
 * roads6.ts (seat h439): a typed correction, and an expired approach erased by the id that the list prints. One project with a real Pi session behind it, so that `eidnara projects` has a line with a path,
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
import { type Rule, scriptedCaptures, shownAs, storedStatements } from "../src/standing-rules";
import { isolate } from "./pair-memory";

const S = process.env.S ?? "";
if (!S) throw new Error("S must name the seat's scratch directory");
const LOG = process.env.ROADS_LOG ?? join(S, "out", "roads6.log");
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const R1: Rule = {
    typed: "Name every temporary file with the prefix zq17.",
    quote: "Name every temporary file with the prefix zq17.",
    stated: "Name every temporary file with the prefix zq17.",
};
const R2: Rule = {
    typed: "Name every temporary file with the prefix kw83.",
    quote: "Name every temporary file with the prefix kw83.",
    stated: "Name every temporary file with the prefix kw83.",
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
    // As `extraction` of typed-walk.ts: a message that states one rule gives it, in place of the other where that is stored.
    live.says = (caller, { lastUser }) => {
        if (caller !== "memory_capture") return undefined;
        const answer = JSON.parse(captureAnswer(lastUser, scriptedCaptures([R1, R2])));
        const stored: { id: string; content: string }[] =
            JSON.parse(lastUser.slice(lastUser.indexOf("{"))).existing_memories ?? [];
        for (const memory of answer.decisions.flatMap((decision: { memories: { quote: string; replaces?: string }[] }) => decision.memories)) {
            const other = memory.quote === R1.quote ? R2 : R1;
            memory.replaces = stored.find(({ content }) => content.includes(other.quote))?.id;
        }
        return JSON.stringify(answer);
    };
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
        const typed = async (text: string, heading = ""): Promise<string> => {
            const shown = talk.client().waitForEvent(
                (event) => event.type === "extension_ui_request" && event.method === "notify" && String(event.message).startsWith(heading),
                { label: text, timeoutMs: 60_000 },
            );
            void talk.client().sendCommand("prompt", { message: text }).catch(() => undefined);
            const message = await shown.then((event) => String(event.message)).catch((error) => `no notice: ${error}`);
            let said = message;
            for (const [from, to] of hide) said = said.split(from).join(to);
            const lines = said.split("\n");
            const cut = heading.includes("Status") ? lines.filter((text) => /Memor/.test(text)) : lines.slice(0, 9);
            say(`## typed in Pi at $W\n> ${text}\nshown:\n${cut.join("\n")}\nat: ${new Date().toISOString()}\n`);
            return message;
        };
        const exported = (label: string) => {
            const file = join(S, "x", "roads6.mem");
            Bun.spawnSync(["rm", "-f", file]);
            const dir = ["--workspace", "any", "--directory", place, "--operator", "opr-h439"];
            Bun.spawnSync([HOST_BIN, "workspace", "archive", ...dir], { env: op });
            host_(`${label} export`, ["workspace", "export", ...dir, "--to", file]);
            Bun.spawnSync([HOST_BIN, "workspace", "restore", ...dir], { env: op });
            const states = Bun.spawnSync(["bash", "-c", `grep -a -o '"state":"[a-z]*"' ${file} | sort | uniq -c | tr '\\n' ' '`]).stdout.toString();
            say(`## ${label}: the states of the file's lines\n${states}\n`);
        };
        const looks = async (label: string) => {
            list(label);
            show(label);
            await typed("/eidnara-memory-mark list --all", "## Eidnara Memory");
            await typed("/eidnara-status", "## Eidnara Status");
            exported(label);
        };

        // Part one: a typed rule and its typed correction, which the scripted reader names as replacing the rule.
        await talk.prompt(R1.typed);
        await until("the first rule stored", async () => (await storedStatements(host, identity())).has(shownAs(R1)));
        await looks("Z01 one typed rule is stored");
        await talk.prompt(R2.typed);
        await until("the correction stored", async () => (await storedStatements(host, identity())).has(shownAs(R2)));
        await looks("Z02 the rule's correction is typed and stored");

        // Part two, on the prototype's plugin: an approach past its expiry, erased by the id that the list prints.
        writeFileSync(join(env.dataDir, "eidnara", "portable-seeding.marker"), "");
        const statement = {
            workspace: "any",
            directory: place,
            existing_project: true,
            write: { put: { name: "exp-old", memory: { category: "REJECTED_APPROACH", summary: "Trigger: a temporary file of the harbor gate is stuck zqexp2\nRejected strategy: force the harbor gate\nRejection reason: it bent the hinge\nExpires at: 1700000000000", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
        };
        host_("Z03 seed exp-old", ["gateway", "--seed", JSON.stringify(statement)]);
        await looks("Z03 a rejected approach that expired in 2023 is seeded");
        const listed = await typed("/eidnara-memory-mark list --all", "## Eidnara Memory");
        const expired = /not listed; its text stays in the store: (mem_[0-9a-f]{32})\./.exec(listed)?.[1] ?? "";
        say(`# the id that the list's line gave for the expired approach: ${expired || "none (the plugin of the default branch prints no such line)"}\n`);
        if (expired !== "") {
            host_("Z04 erase by the listed id", ["workspace", "erase-record", "--workspace", "any", "--directory", place, "--key", expired, "--operator", "opr-h439"]);
            await looks("Z04 behind the erase of the expired approach by the id that the list printed");
            const left = Bun.spawnSync(["bash", "-c", `grep -r -a -l zqexp2 ${env.dataDir} --exclude-dir=lifecycle | wc -l`]).stdout.toString().trim();
            say(`## Z04: files under the data root that hold the expired approach's made-up word zqexp2\n${left}\n`);
        }
        await talk.close();
    } finally {
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
