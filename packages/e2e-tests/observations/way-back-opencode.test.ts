/**
 * The way back in OpenCode, by the README's own words (outside seat h571; an observation run on a branch of its own,
 * in no gate and no lane). The stages are those of `way-back-pi.test.ts`: a rule typed once in a checkout, the checkout
 * renamed, an empty directory at the old path, the old name again, an export at the old path with an import for the
 * new folder, and the old name once more behind the export's archive. Each stage records what the first request of a
 * new session holds of the rule, what `/eidnara-status` and `/eidnara-memory-mark list` answer, and what
 * `eidnara projects` and `eidnara-host workspace` print, as JSON lines in the file that `H571_OUT` names.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, renameSync, rmdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk, spawnFoldingOpencode } from "../src/bedrock-peer/opencode-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
} from "../src/opencode-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    memoryBlock,
    RULE,
    type Rule,
    requestsFor,
    shownAs,
    standingRules,
    state,
    storedStatements,
} from "../src/standing-rules";

/** The rule of the plain folder above which a `.git` comes to stand. */
const PLAIN: Rule = {
    typed: "Always begin the names of branches with kd31.",
    quote: "Always begin the names of branches with kd31.",
    stated: "Always begin the names of branches with kd31.",
};

/** The rule of the repository inside a checkout whose own `.git` is then removed. */
const INNER: Rule = {
    typed: "Always end the names of tags with pw58.",
    quote: "Always end the names of tags with pw58.",
    stated: "Always end the names of tags with pw58.",
};

const active = rustPrereqs.ok && detectHarnessRuntimeSources().ok;
const OUT = process.env.H571_OUT ?? join(tmpdir(), "h571-way-back-opencode.jsonl");
const record = (row: Record<string, unknown>): void =>
    appendFileSync(OUT, `${JSON.stringify(row)}\n`);

describe.skipIf(!active)("the way back to a renamed checkout's rules, in OpenCode", () => {
    let product: BedrockProduct | undefined;
    let env: IsolatedEnv | undefined;
    let host: HermeticHostStack | undefined;
    let opencode: SpawnedOpencode | undefined;

    /** An OpenCode started anew in `workdir`, and its talk. */
    const at = async (workdir: string) => {
        if (!product || !env || !host) throw new Error("nothing was started");
        await opencode?.kill();
        opencode = await spawnFoldingOpencode(product.peers, { ...env, workdir }, host);
        return opencodeTalk(product.peers, { ...env, workdir }, host, opencode, workdir);
    };

    const session = async (stage: string, workdir: string, rule = RULE): Promise<string[]> => {
        const t = await at(workdir);
        const id = await t.open();
        const prompt = `What is left to do here? (${stage})`;
        await t.prompt(prompt);
        const request = requestsFor(t.peer, prompt).at(-1);
        if (!request)
            throw new Error(`the provider got no request at ${stage}\n${t.diagnostics()}`);
        const rules = standingRules(request);
        const stored = await storedStatements(t.host, t.identity(id)).then(
            (map) => [...map.entries()],
            (error) => `NOT READ: ${String(error).slice(0, 200)}`,
        );
        const status = await t.command("eidnara-status", "");
        const list = await t.command("eidnara-memory-mark", "list");
        record({
            stage,
            workdir,
            rule_in_block: rules.includes(shownAs(rule)),
            block_rules: rules,
            block_bytes: memoryBlock(request).length,
            stored,
            status: status
                .split("\n")
                .filter((l) => /capture|memory|memories|project|folder|Name|archiv/i.test(l)),
            list,
        });
        return rules;
    };

    const shell = (stage: string, program: string | undefined, args: string[]): string => {
        if (!program || !env) return "";
        const run = spawnSync(program, args, {
            encoding: "utf8",
            env: {
                PATH: process.env.PATH ?? "",
                HOME: dirname(env.configDir),
                XDG_DATA_HOME: env.dataDir,
                XDG_CONFIG_HOME: env.configDir,
            },
        });
        record({
            stage,
            typed: [program.split("/").at(-1), ...args].join(" "),
            stdout: run.stdout,
            stderr: run.stderr,
            status: run.status,
        });
        return run.stdout;
    };
    const projects = (stage: string) => shell(stage, process.env.H571_EIDNARA, ["projects"]);
    const workspace = (stage: string, ...args: string[]) =>
        shell(stage, process.env.H571_HOST, ["workspace", ...args]);

    beforeAll(async () => {
        product = await startBedrockProduct();
        env = createIsolatedEnv();
        // The directory that holds the work directory, the data root and the configuration, removed at the end.
        noteFixtureRoot(dirname(env.workdir));
        mkdirSync(join(env.workdir, ".git"), { recursive: true });
        host = await product.startHost(env.dataDir, await buildDirectHostFixture());
    }, 900_000);

    afterAll(async () => {
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        if (env) removeFixtureRoot(dirname(env.workdir));
    });

    it("is walked stage by stage, and each stage is recorded", async () => {
        if (!env) throw new Error("nothing was started");
        const old = env.workdir;
        const moved = `${env.workdir}-renamed`;
        record({ stage: "start", old, moved, data_root: env.dataDir });

        const stored = await state(await at(old), [RULE]);
        expect(stored.get(shownAs(RULE))).toBe("visible");
        expect(await session("1 before the rename", old)).toContain(shownAs(RULE));
        projects("1 before the rename");

        await opencode?.kill();
        renameSync(old, moved);
        expect(await session("2 renamed, a new session in the new folder", moved)).not.toContain(
            shownAs(RULE),
        );
        projects("2 renamed");

        await opencode?.kill();
        mkdirSync(old);
        await session("3 an empty directory at the old path, opened in a session", old);
        projects("3 an empty directory at the old path");
        await opencode?.kill();
        // OpenCode can leave files of its own in the directory that it was opened in.
        record({
            stage: "3 the empty directory behind the session",
            removed: spawnSync("rmdir", [old]).status === 0,
            holds: spawnSync("ls", ["-A", old], { encoding: "utf8" }).stdout,
        });
        spawnSync("rm", ["-rf", "--", old]);

        renameSync(moved, old);
        expect(await session("4 the old name again", old)).toContain(shownAs(RULE));
        await opencode?.kill();
        renameSync(old, moved);

        mkdirSync(old);
        workspace(
            "5 export and import",
            "archive",
            "--workspace",
            "x",
            "--directory",
            old,
            "--operator",
            "me",
        );
        const file = join(dirname(env.dataDir), "memory.jsonl");
        workspace(
            "5 export and import",
            "export",
            "--workspace",
            "x",
            "--directory",
            old,
            "--operator",
            "me",
            "--to",
            file,
        );
        rmdirSync(old);
        workspace(
            "5 export and import",
            "import",
            "--workspace",
            "x",
            "--directory",
            moved,
            "--operator",
            "me",
            "--from",
            file,
        );
        await session("5 behind the import, a new session in the new folder", moved);
        projects("5 behind the import");

        await opencode?.kill();
        renameSync(moved, old);
        await session("6 the old name again, behind the archive of the export", old);
        projects("6 the old name again, behind the archive");
        workspace(
            "6 the old name again, behind the archive",
            "show",
            "--workspace",
            "x",
            "--directory",
            old,
        );

        // The hand-over's last step at the old path, and what it does to the messages that wait there.
        await opencode?.kill();
        const order = ["--workspace", "x", "--directory", old, "--operator", "me"];
        workspace("6b the hand-over's last step at the old path", "delete-memory", ...order);
        workspace("6b the hand-over's last step at the old path", "restore", ...order);
        projects("6b behind delete-memory and restore at the old path");
        await session("6b behind delete-memory and restore, a new session", old);
    }, 1_500_000);

    it("is walked for a plain folder above which a .git comes to stand", async () => {
        if (!env) throw new Error("nothing was started");
        const above = join(dirname(env.workdir), "above");
        const plain = join(above, "plain");
        mkdirSync(plain, { recursive: true });
        record({ stage: "start of the plain folder", plain, above });

        const stored = await state(await at(plain), [PLAIN]);
        expect(stored.get(shownAs(PLAIN))).toBe("visible");
        expect(await session("A the plain folder, before", plain, PLAIN)).toContain(shownAs(PLAIN));

        await opencode?.kill();
        mkdirSync(join(above, ".git"));
        await session("B a .git stands above the folder", plain, PLAIN);
        projects("B a .git stands above the folder");

        await opencode?.kill();
        renameSync(plain, `${plain}-renamed`);
        projects("C the folder renamed below that .git");
        mkdirSync(plain);
        await session("C an empty directory at the old path, as the list says", plain, PLAIN);
        projects("C an empty directory at the old path");

        await opencode?.kill();
        mkdirSync(join(plain, ".git"), { recursive: true });
        await session("D an empty .git of its own in that directory", plain, PLAIN);
        projects("D an empty .git of its own");
    }, 1_500_000);
    it("is walked for a repository inside a checkout whose own .git is removed", async () => {
        if (!env) throw new Error("nothing was started");
        const outer = join(dirname(env.workdir), "outer");
        const inner = join(outer, "vendor", "inner");
        mkdirSync(join(inner, ".git"), { recursive: true });
        mkdirSync(join(outer, ".git"));
        record({ stage: "start of the inner repository", inner, outer });

        const stored = await state(await at(inner), [INNER]);
        expect(stored.get(shownAs(INNER))).toBe("visible");
        expect(await session("E the inner repository, before", inner, INNER)).toContain(
            shownAs(INNER),
        );

        // The act: the inner repository's own `.git` is removed, and the folder is the checkout's.
        await opencode?.kill();
        rmdirSync(join(inner, ".git"));
        await session("F the inner .git removed", inner, INNER);
        projects("F the inner .git removed");

        // The README's device: an empty `.git` of its own.
        await opencode?.kill();
        mkdirSync(join(inner, ".git"));
        await session("G an empty .git of its own again", inner, INNER);
        projects("G an empty .git of its own again");
    }, 1_500_000);
});
