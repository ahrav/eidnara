/**
 * The way back in Pi, by the README's own words (outside seat h571; an observation run on a branch of its own, in no
 * gate and no lane). A rule is typed once in a checkout and read for memory by the scripted extractor. The checkout is
 * then renamed, and each way back that the README's paragraph "Moved and copied checkouts" and its sentence "Outside a
 * container too the path is what counts" name is walked: an empty directory at the old path opened in a session, the
 * old name again, and an export at the old path with an import for the new folder. Each stage records what the first
 * request of a new session holds of the rule, what Pi told its user, and what `eidnara projects` and
 * `eidnara-host workspace` print, as JSON lines in the file that `H571_OUT` names.
 *
 * `H571_EIDNARA` is the installed `eidnara` command and `H571_HOST` the installed `eidnara-host`; without them the
 * shell commands are left out and the run still records the sessions. No model is asked: the peer is the repository's
 * loopback one.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    appendFileSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    renameSync,
    rmdirSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    memoryBlock,
    RULE,
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    state,
    storedRows,
    storedStatements,
} from "../src/standing-rules";

const LATER: Rule = {
    typed: "Keep each commit to one topic.",
    quote: "Keep each commit to one topic.",
    stated: "Keep each commit to one topic.",
};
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

const active = rustPrereqs.ok && detectPiPrereqs().ok && detectHarnessRuntimeSources().ok;
const OUT = process.env.H571_OUT ?? join(tmpdir(), "h571-way-back-pi.jsonl");
const record = (row: Record<string, unknown>): void =>
    appendFileSync(OUT, `${JSON.stringify(row)}\n`);

describe.skipIf(!active)("the way back to a renamed checkout's rules, in Pi", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let hostRoot: string | undefined;
    let dataDir = "";
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;

    /** A Pi of the project at `workdir`; the one before it is closed. */
    const at = async (workdir: string): Promise<ReturnType<typeof piTalk>> => {
        if (!product || !env || !host) throw new Error("nothing was started");
        await talk?.close();
        talk = piTalk(product.peers, { ...env, workdir }, host);
        return talk;
    };

    /** What the extension of the open session shows for `line`, or why it showed nothing within 20 seconds. */
    const shownFor = async (line: string, heading: string): Promise<string> => {
        if (!talk) throw new Error("nothing was started");
        const shown = talk
            .client()
            .waitForEvent(
                (event) =>
                    event.type === "extension_ui_request" &&
                    event.method === "notify" &&
                    String(event.message).startsWith(heading),
                { label: line, timeoutMs: 20_000 },
            );
        void talk
            .client()
            .sendCommand("prompt", { message: line })
            .catch(() => undefined);
        return shown.then(
            (event) => String(event.message),
            (error) => `NOTHING SHOWN: ${String(error).slice(0, 200)}`,
        );
    };

    /** One new session at `workdir`: its first request's rules, its notices, its status and its list. */
    const session = async (stage: string, workdir: string, rule = RULE): Promise<string[]> => {
        const t = await at(workdir);
        const id = await t.open();
        // What the extension shows beside its notices from here on: the footer and the like.
        const ui: string[] = [];
        t.client().onEvent((event) => {
            if (event.type === "extension_ui_request" && event.method !== "notify")
                ui.push(JSON.stringify(event).slice(0, 400));
        });
        const unasked = [...t.notices];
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
        const unaskedBehindTurn = t.notices.filter((n) => !unasked.includes(n));
        const status = await shownFor("/eidnara-status", "## Eidnara Status");
        const list = await shownFor("/eidnara-memory-mark list", "## Eidnara Memory");
        record({
            stage,
            workdir,
            rule_in_block: rules.includes(shownAs(rule)),
            block_rules: rules,
            block_bytes: memoryBlock(request).length,
            stored,
            unasked_at_start: unasked,
            unasked_behind_first_turn: unaskedBehindTurn,
            ui: [...new Set(ui)],
            status: status
                .split("\n")
                .filter((l) => /capture|memory|memories|project|folder|Name|archiv/i.test(l)),
            list,
        });
        return rules;
    };

    /** One line typed in a shell of the data root, with its output and status. */
    const shell = (stage: string, program: string | undefined, args: string[]): string => {
        if (!program || !env) return "";
        const run = spawnSync(program, args, {
            encoding: "utf8",
            env: {
                PATH: process.env.PATH ?? "",
                HOME: env.baseDir,
                XDG_DATA_HOME: dataDir,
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
        hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h571-way-back-"))));
        dataDir = join(hostRoot, "data");
        mkdirSync(dataDir);
        env = createPiIsolatedEnv();
        noteFixtureRoot(env.baseDir);
        mkdirSync(join(env.workdir, ".git"));
        host = await product.startHost(dataDir, await buildDirectHostFixture());
    }, 900_000);

    afterAll(async () => {
        try {
            await talk?.close();
        } finally {
            try {
                await host?.stop();
            } finally {
                await product?.stop();
            }
        }
        if (env) removeFixtureRoot(env.baseDir);
        if (hostRoot) removeFixtureRoot(hostRoot);
    });

    it("is walked stage by stage, and each stage is recorded", async () => {
        if (!env) throw new Error("nothing was started");
        const old = env.workdir;
        const moved = `${env.workdir}-renamed`;
        record({ stage: "start", old, moved, data_root: dataDir });

        // The rule is typed once and read for memory.
        const stored = await state(await at(old), [RULE]);
        expect(stored.get(shownAs(RULE))).toBe("visible");
        expect(await session("1 before the rename", old)).toContain(shownAs(RULE));
        projects("1 before the rename");
        workspace("1 before the rename", "show", "--workspace", "x", "--directory", old);

        // The act: the checkout is renamed.
        await talk?.close();
        renameSync(old, moved);
        expect(await session("2 renamed, a new session in the new folder", moved)).not.toContain(
            shownAs(RULE),
        );
        projects("2 renamed");
        workspace("2 renamed", "show", "--workspace", "x", "--directory", old);
        workspace("2 renamed", "show", "--workspace", "x", "--directory", moved);

        // "open the old folder in a session, find it with /eidnara-memory-mark list": the old folder is gone, so an
        // empty directory is made there, which the README names for the export and the erase.
        await talk?.close();
        mkdirSync(old);
        await session("3 an empty directory at the old path, opened in a session", old);
        projects("3 an empty directory at the old path");
        await talk?.close();
        rmdirSync(old);

        // W1: "Give the folder its old name again and they are there again, with no command."
        renameSync(moved, old);
        expect(await session("4 the old name again", old)).toContain(shownAs(RULE));
        await talk?.close();
        renameSync(old, moved);

        // W2: "an export and an import bring them to the new folder, for a search and not for the block".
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
        const file = join(hostRoot ?? tmpdir(), "memory.jsonl");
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
        workspace("5 export and import", "show", "--workspace", "x", "--directory", moved);
        await session("5 behind the import, a new session in the new folder", moved);
        projects("5 behind the import");

        // "state a rule again in a session to have it there. The rule then stands twice".
        const restating = await at(moved);
        await state(restating, [RULE]);
        const rows = await storedRows(restating.host, restating.identity(await restating.open()));
        record({
            stage: "5b the rule stated again in the new folder",
            rows: rows.filter(({ summary }) => summary === shownAs(RULE)),
        });
        await session("5b behind the restatement, a new session in the new folder", moved);

        // The old name once more, behind the export's archive.
        await talk?.close();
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

        // A rule typed there, under the archive that the export left, and then the restore.
        const t = await at(old);
        t.peer.captures = scriptedCaptures([LATER]);
        const typedIn = await t.open();
        await t.prompt(LATER.typed);
        await new Promise((resolve) => setTimeout(resolve, 8_000));
        const waits = await t.host
            .contextRequest(t.identity(typedIn), {
                method: "memory.capture.status",
                session_id: typedIn,
            })
            .then(JSON.stringify, String);
        record({
            stage: "7 a rule typed under the archive",
            typed: LATER.typed,
            capture_status: waits,
            unasked: [...t.notices],
        });
        workspace(
            "7 the restore",
            "restore",
            "--workspace",
            "x",
            "--directory",
            old,
            "--operator",
            "me",
        );
        await new Promise((resolve) => setTimeout(resolve, 8_000));
        const rules = await session("7 behind the restore, a new session", old);
        record({
            stage: "7 behind the restore",
            first_rule_in_block: rules.includes(shownAs(RULE)),
            rule_typed_under_the_archive_in_block: rules.includes(shownAs(LATER)),
        });
        projects("7 behind the restore");
    }, 1_500_000);

    it("is walked for a plain folder above which a .git comes to stand", async () => {
        if (!env) throw new Error("nothing was started");
        const above = join(env.baseDir, "above");
        const plain = join(above, "plain");
        mkdirSync(plain, { recursive: true });
        record({ stage: "start of the plain folder", plain, above });

        const stored = await state(await at(plain), [PLAIN]);
        expect(stored.get(shownAs(PLAIN))).toBe("visible");
        expect(await session("A the plain folder, before", plain, PLAIN)).toContain(shownAs(PLAIN));

        // The act: `git init` in the folder above.
        await talk?.close();
        mkdirSync(join(above, ".git"));
        await session("B a .git stands above the folder", plain, PLAIN);
        projects("B a .git stands above the folder");
        workspace(
            "B a .git stands above the folder",
            "show",
            "--workspace",
            "x",
            "--directory",
            plain,
        );

        // The folder is renamed as well, and the list's own sentence is followed: an empty directory at that path.
        await talk?.close();
        renameSync(plain, `${plain}-renamed`);
        projects("C the folder renamed below that .git");
        mkdirSync(plain);
        await session("C an empty directory at the old path, as the list says", plain, PLAIN);
        projects("C an empty directory at the old path");

        // The README's device: an empty `.git` of its own.
        await talk?.close();
        mkdirSync(join(plain, ".git"));
        await session("D an empty .git of its own in that directory", plain, PLAIN);
        projects("D an empty .git of its own");
    }, 1_500_000);
    it("is walked for a repository inside a checkout whose own .git is removed", async () => {
        if (!env) throw new Error("nothing was started");
        const outer = join(env.baseDir, "outer");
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
        await talk?.close();
        rmdirSync(join(inner, ".git"));
        await session("F the inner .git removed", inner, INNER);
        projects("F the inner .git removed");

        // The README's device: an empty `.git` of its own.
        await talk?.close();
        mkdirSync(join(inner, ".git"));
        await session("G an empty .git of its own again", inner, INNER);
        projects("G an empty .git of its own again");
    }, 1_500_000);
});
