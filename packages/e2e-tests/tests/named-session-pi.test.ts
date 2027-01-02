/**
 * Whose name a session of Pi goes by once the user file names another person: the name of the last load of the
 * extension, which is at Pi's start, at a new session, at a reload and at a resumed session. The status says it, and
 * the daemon keeps what is typed under it. What was stated under no name is everybody's, and so is a mark on it.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { REQUIRED, waitFor } from "../src/bedrock-peer/scenario";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    RULE,
    type Rule,
    requestsFor,
    shownAs,
    standingRules,
    state,
    storedStatements,
} from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok;

/** Pi's RPC has no reload of its own, and a command of an extension can ask for one. */
const RELOADER = `export default (pi) =>
    pi.registerCommand("test-reload", { description: "Reloads", handler: (_args, ctx) => ctx.reload() });
`;

const INDENT = "Indent each file with four spaces.";
const CAROLS: Rule = { typed: INDENT, quote: INDENT, stated: INDENT };
const LINTER = "Always run the linter before you commit.";
const NOBODYS: Rule = { typed: LINTER, quote: LINTER, stated: LINTER };
const LOWER = "Write every test name in lower case.";
const NOBODYS_TOO: Rule = { typed: LOWER, quote: LOWER, stated: LOWER };

describe.skipIf(!active)("the name of a Pi session behind a change of the user file", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let hostRoot: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;

    /**
     * What the extension of the open session shows for `line`: its answer, or the question that it asks first. Another
     * notice does not begin with the answer's heading.
     */
    const shownFor = async (
        line: string,
        method: "notify" | "confirm",
        heading = "",
    ): Promise<string> => {
        if (!talk) throw new Error("nothing was started");
        const shown = talk
            .client()
            .waitForEvent(
                (event) =>
                    event.type === "extension_ui_request" &&
                    event.method === method &&
                    String(event.message).startsWith(heading),
                { label: line },
            );
        // The command of a question that nobody answers ends with its session.
        void talk
            .client()
            .sendCommand("prompt", { message: line })
            .catch(() => undefined);
        return String((await shown).message);
    };

    /** The rules of the block in the first request of a new session, sorted. */
    const rulesGivenFor = async (prompt: string): Promise<string[]> => {
        if (!talk) throw new Error("nothing was started");
        await talk.open();
        await talk.prompt(prompt);
        const [request] = requestsFor(talk.peer, prompt);
        if (!request) throw new Error("the provider got no request");
        return standingRules(request).sort();
    };

    beforeAll(async () => {
        product = await startBedrockProduct();
        hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "eidnara-named-pi-"))));
        const dataDir = join(hostRoot, "data");
        mkdirSync(dataDir);
        env = createPiIsolatedEnv();
        noteFixtureRoot(env.baseDir);
        writeFileSync(join(env.agentDir, "extensions", "reloader.ts"), RELOADER);
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        await awaitStore(host, env.workdir);
    }, 600_000);

    afterAll(async () => {
        // A process that did not stop fails the file and keeps its directories.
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

    it("is kept while the session is open, for what it captures too, and read anew at a new session, at a reload and at a resumed one", async () => {
        if (!product || !env || !host) throw new Error("nothing was started");
        await talk?.close();
        talk = piTalk(product.peers, env, host, {
            ...(PI_CLI === null ? {} : { command: PI_CLI }),
            principal: "alice",
        });
        const client = () => (talk as ReturnType<typeof piTalk>).client();
        const file = join(env.configDir, "eidnara", "eidnara.jsonc");
        const names = (principal: string) =>
            writeFileSync(
                file,
                JSON.stringify({ ...JSON.parse(readFileSync(file, "utf8")), principal }),
            );
        const named = async (): Promise<string | undefined> =>
            /^Name: (\S+)/m.exec(
                await shownFor("/eidnara-status", "notify", "## Eidnara Status"),
            )?.[1];
        const stateOf = async () =>
            (await client().sendCommand<{ sessionId?: string; sessionFile?: string }>("get_state"))
                .data;
        const sessionId = async () => (await stateOf())?.sessionId;

        const open = await talk.open();
        expect(await named()).toBe("alice");
        names("bob");
        expect(await named()).toBe("alice");

        // The open session is the one that states the rule.
        const hers = await state({ ...talk, open: async () => open }, [RULE]);
        expect(hers.has(shownAs(RULE))).toBe(true);
        const his = { ...talk.identity("ses-bob"), principal: "bob" };
        expect((await storedStatements(host, his)).has(shownAs(RULE))).toBe(false);
        expect(await named()).toBe("alice");
        const sessionPath = (await stateOf())?.sessionFile;

        await client().sendCommand("new_session");
        const next = await sessionId();
        if (next === undefined) throw new Error("the new session has no id");
        expect(next).not.toBe(open);
        expect(await named()).toBe("bob");

        names("carol");
        expect(await named()).toBe("bob");
        await client().sendCommand("prompt", { message: "/test-reload" });
        expect(await named()).toBe("carol");
        expect(await sessionId()).toBe(next);
        // The daemon holds what is typed now as hers too.
        const hersToo = { ...talk.identity(next), principal: "carol" };
        const carols = await state({ ...talk, open: async () => next, identity: () => hersToo }, [
            CAROLS,
        ]);
        expect(carols.has(shownAs(CAROLS))).toBe(true);
        expect((await storedStatements(host, his)).has(shownAs(CAROLS))).toBe(false);

        names("dave");
        await client().sendCommand("switch_session", { sessionPath });
        expect(await sessionId()).toBe(open);
        expect(await named()).toBe("dave");
    }, 300_000);

    it("gives a session that names a person what was captured with no name set, calls it the project's, and takes it out of everybody's block at a mark", async () => {
        if (!product || !env || !host) throw new Error("nothing was started");
        await talk?.close();
        talk = piTalk(product.peers, env, host);
        const stated = await state(talk, [NOBODYS, NOBODYS_TOO]);
        for (const rule of [NOBODYS, NOBODYS_TOO]) expect(stated.has(shownAs(rule))).toBe(true);
        await talk.close();

        talk = piTalk(product.peers, env, host, { principal: "bob" });
        expect(await rulesGivenFor("What is left to do here?")).toEqual(
            [shownAs(NOBODYS), shownAs(NOBODYS_TOO)].sort(),
        );

        const list = await shownFor("/eidnara-memory-mark list", "notify", "## Eidnara Memory");
        expect(list).toContain(
            '\nThis session reads as "bob": 0 of them are kept under that name, 2 for the project.\n',
        );
        const [, id] =
            /^- (\S+)\n {2}block, the project's: A user stated: Always run the linter/m.exec(
                list,
            ) ?? [];
        expect(id).toBeDefined();
        expect(list).toContain(
            '\n"the project\'s": kept for every session of this project, whatever name it has. A mark changes it for all of them.\n',
        );
        expect(await shownFor(`/eidnara-memory-mark mark_stale ${id}`, "confirm")).toEndWith(
            '\nThis memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.',
        );

        // His mark takes it out of the block of a session that names nobody too, and the other rule stays.
        const his = talk.identity(await talk.open());
        await talk
            .client()
            .sendCommand("prompt", { message: `/eidnara-memory-mark mark_stale ${id} --yes` });
        const on = host;
        await waitFor(
            "bob's mark",
            async () =>
                (await storedStatements(on, his)).get(shownAs(NOBODYS)) === "labeled" || undefined,
            30_000,
            talk.diagnostics,
        );
        await talk.close();
        talk = piTalk(product.peers, env, host);
        expect(await rulesGivenFor("And what is left for others?")).toEqual([shownAs(NOBODYS_TOO)]);
    }, 300_000);
});

describe.skipIf(active || !REQUIRED)("a named session in Pi: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(
            active,
            `${rustPrereqs.skipReason ?? ""} ${piPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`,
        ).toBe(true);
    });
});
