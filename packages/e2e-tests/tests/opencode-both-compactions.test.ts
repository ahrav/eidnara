/**
 * A summarizer that the person named in her file, in a real OpenCode whose own compaction is on (#1324): who compacts a
 * session that fills its window, and what stays of Eidnara. The builds before gave such a session nothing of it.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { ConverseRequest } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk, spawnFoldingOpencode } from "../src/bedrock-peer/opencode-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    openCodeChildEnv,
    type SpawnedOpencode,
    spawnOpencode,
    userEidnaraConfigPath,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { type Rule, requestsFor, shownAs, standingRules, state } from "../src/standing-rules";

const active = rustPrereqs.ok && detectHarnessRuntimeSources().ok;
const rule = (typed: string): Rule => ({ typed, quote: typed, stated: typed });
const FIRST = rule("Name every temporary file with the prefix zq17.");
const BALLAST = "ballast words ".repeat(400);
const TOOLS = ["eidnara_memory", "eidnara_note", "eidnara_search"];
const NO_SUMMARY = "So Eidnara makes no summary, and nothing else of it is off.";
const WAYS = ["`eidnara setup --harness opencode`", "set compaction.enabled to false"];

describe.skipIf(!active)("a named summarizer beside OpenCode's own compaction", () => {
    let product: BedrockProduct;
    let env: IsolatedEnv;
    let host: HermeticHostStack;
    let opencode: SpawnedOpencode | undefined;

    /** Writes the person's two files as setup leaves them for a summarizer. */
    async function home(daemonEnv: Record<string, string> = {}) {
        await opencode?.kill();
        await host?.stop();
        env = createIsolatedEnv();
        host = await product.startHost(env.dataDir, await buildDirectHostFixture(), { daemonEnv });
        await awaitStore(host, env.workdir);
        opencode = await spawnFoldingOpencode(product.peers, env, host);
        return opencodeTalk(product.peers, env, host, opencode);
    }

    const edit = (file: string, keys: object): void =>
        writeFileSync(file, JSON.stringify({ ...JSON.parse(readFileSync(file, "utf8")), ...keys }));

    /** Starts OpenCode over those files with `compaction` in its own, or with no such key. */
    async function start(compaction: object | undefined) {
        await opencode?.kill();
        edit(join(env.configDir, "opencode.json"), { compaction });
        opencode = await spawnOpencode({
            mockProviderURL: "",
            existingEnv: env,
            keepsConfigs: true,
            provisionHost: false,
            bedrock: { region: CREDENTIALS.region, model: MODEL },
            extraEnv: AWS_ENV,
        });
        return opencodeTalk(product.peers, env, host, opencode);
    }

    /** What the request that answered `text` offered of Eidnara. */
    const given = (text: string) => {
        const request = requestsFor(product.peers.live, text).at(-1);
        if (!request) throw new Error(`no request for ${text}`);
        const tools = request.toolNames.filter((name) => name.startsWith("eidnara")).sort();
        return { tools, rules: standingRules(request) };
    };

    /** Fills the window of a new session once, and says who made a summary of it and what a later request holds. */
    async function fill(talk: Awaited<ReturnType<typeof start>>) {
        const { live, closure } = product.peers;
        const own = () => requestsFor(live, "anchored summary").length;
        const eidnaras = () =>
            closure.requests.filter(({ caller }) => caller === "history_summarizer").length;
        const behind = () => requestsFor(live, "behind it, turn");
        const before = [own(), eidnaras(), behind().length] as const;
        await talk.open();
        live.conversationInputTokens = 3_000;
        for (let turn = 1; turn <= 10; turn += 1) await talk.prompt(`filler ${turn}: ${BALLAST}`);
        // One answer reports a full window. Where each did, OpenCode would compact without an end.
        let isFull = true;
        live.says = (caller: unknown, _: ConverseRequest) => {
            if (caller !== "conversation") return undefined;
            live.conversationInputTokens = isFull ? 29_000 : 500;
            isFull = false;
        };
        await talk.prompt(`the turn that fills the window: ${BALLAST}`);
        const first = `filler 1: ${BALLAST}`.trim();
        let last = first;
        // Eidnara's summary is made beside the turns, so how many of them go by is the machine's matter, and the test's
        // own time ends one that waits for a summary that does not come.
        for (let turn = 1; turn <= 3 || last.includes(first); turn += 1) {
            await talk.prompt(`behind it, turn ${turn}.`);
            last = behind().slice(before[2]).at(-1)?.request?.messages ?? first;
            await Bun.sleep(250);
        }
        live.says = undefined;
        return {
            own: own() - before[0],
            eidnaras: eidnaras() - before[1],
            // The heading of a part of Eidnara's history, in place of the first filler.
            holdsFold: /## \d+-\d+ /.test(last),
            tools: given("behind it, turn").tools,
        };
    }

    beforeAll(async () => {
        product = await startBedrockProduct();
        await state(await home(), [FIRST]);
    }, 900_000);

    afterAll(async () => {
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
    });

    it.each([
        ["is written on", { auto: true }, "Always begin the names of branches with kd31."],
        ["stands in no file", undefined, "Always begin the titles of issues with mz77."],
    ])(
        "one of the two compacts, and a rule typed there stands in the next session, where OpenCode's %s",
        async (place, compaction, typed) => {
            const talk = await start(compaction);
            await state(talk, [rule(typed)]);
            const { tools, rules } = given(typed);
            expect(tools).toEqual(compaction ? TOOLS : [...TOOLS, "eidnara_reduce"].sort());
            expect(rules).toContain(shownAs(FIRST));
            const status = await talk.command("eidnara-status", "");
            expect(status.includes(NO_SUMMARY)).toBe(compaction !== undefined);
            expect(status.includes("nobody set OpenCode's compaction.auto")).toBe(
                compaction === undefined,
            );
            const made = await fill(talk);
            expect({ ...made, eidnaras: made.eidnaras > 0 }).toEqual(
                compaction
                    ? { own: 1, eidnaras: false, holdsFold: false, tools }
                    : { own: 0, eidnaras: true, holdsFold: true, tools },
            );
            await talk.open();
            await talk.prompt(`Next, where it ${place}?`);
            expect(given(`Next, where it ${place}?`).rules).toContain(shownAs(rule(typed)));
        },
        300_000,
    );

    it("OpenCode compacts a subagent that fills its window, and not the session that waits for it, where nobody wrote a word on it", async () => {
        const talk = await start(undefined);
        const { live } = product.peers;
        let handed = false;
        live.says = (caller, { lastUser }) => {
            if (caller !== "conversation") return undefined;
            live.conversationInputTokens = lastUser.endsWith("Count the folders.") ? 29_000 : 500;
            if (lastUser.endsWith("§ Take your time.")) {
                const command = "touch works; until test -e over; do sleep 0.2; done";
                return { id: "tool_wait", tool: "bash", input: { command, description: "wait" } };
            }
            if (handed || !lastUser.endsWith("§ Hand it on.")) return undefined;
            handed = true;
            const input = {
                description: "count",
                prompt: "Count the folders.",
                subagent_type: "general",
            };
            return { id: "tool_task", tool: "task", input };
        };
        const before = requestsFor(live, "anchored summary").length;
        // A third session of the same OpenCode, which Eidnara summarizes, works all the while.
        const works = await opencodeTalk(product.peers, env, host, opencode as SpawnedOpencode);
        await works.open();
        const other = works.prompt("Take your time.");
        try {
            while (!existsSync(join(env.workdir, "works"))) await Bun.sleep(100);
            await talk.open();
            await talk.prompt("Hand it on.");
            await talk.prompt("And now?");
        } finally {
            live.says = undefined;
            writeFileSync(join(env.workdir, "over"), "");
            await other;
        }
        const made = requestsFor(live, "anchored summary").slice(before);
        expect(made.map(({ request }) => request?.lastUser.includes("Count the folders."))).toEqual(
            [true],
        );
    }, 300_000);

    it("`opencode run` has the memory and the tools there, and its status command answers", async () => {
        const run = async (...args: string[]) => {
            const extraEnv = { ...AWS_ENV, PWD: env.workdir };
            const child = Bun.spawn(["opencode", "run", ...args], {
                cwd: env.workdir,
                env: openCodeChildEnv(env, { fixtureKey: false, extraEnv }),
                stdio: ["ignore", "ignore", "pipe"],
                timeout: 200_000,
            });
            const said = Bun.stripANSI(await new Response(child.stderr).text());
            await child.exited;
            if (child.signalCode) throw new Error(`opencode run was ended: ${said}`);
            return said;
        };
        await start({ auto: true });
        await run("--model", MODEL_REF, "Good morning in a run.");
        const { tools, rules } = given("Good morning in a run.");
        expect(tools).toEqual(TOOLS);
        expect(rules).toContain(shownAs(FIRST));
        const said = await run("--command", "eidnara-status");
        for (const words of ["Eidnara Status", NO_SUMMARY, ...WAYS]) expect(said).toContain(words);
    }, 450_000);

    it("what was stored is served again once Eidnara is turned on beside a compaction that was restored", async () => {
        for (const enabled of [false, true]) {
            edit(userEidnaraConfigPath(env), { enabled });
            const talk = await start({ auto: true });
            await talk.open();
            await talk.prompt(`Good morning with ${enabled}.`);
            const { tools, rules } = given(`Good morning with ${enabled}.`);
            expect(tools).toEqual(enabled ? TOOLS : []);
            expect(rules.includes(shownAs(FIRST))).toBe(enabled);
        }
    }, 150_000);

    it("OpenCode compacts a session that Eidnara's daemon can make no summary of, where nobody wrote a word on it", async () => {
        await home({ EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER: "1" });
        const made = await fill(await start(undefined));
        const tools = expect.arrayContaining(TOOLS);
        expect(made).toEqual({ own: 1, eidnaras: 0, holdsFold: false, tools });
    }, 300_000);

    /** OpenCode's own road `path` under its sessions, as its terminal calls it. */
    async function call(path: string, body?: object) {
        const answer = await fetch(
            `${opencode?.url}/session/${path}?directory=${encodeURIComponent(env.workdir)}`,
            {
                method: body ? "POST" : "GET",
                headers: { "content-type": "application/json" },
                body: body && JSON.stringify(body),
                signal: AbortSignal.timeout(180_000),
            },
        );
        return answer.json();
    }
    const compact = (id: string) =>
        call(`${id}/summarize`, { providerID: "amazon-bedrock", modelID: MODEL });

    /** What OpenCode has its terminals show from here on, once one of them starts with `words`. */
    async function notices() {
        const end = new AbortController();
        const { body } = await fetch(
            `${opencode?.url}/event?directory=${encodeURIComponent(env.workdir)}`,
            { signal: end.signal },
        );
        const shown: string[] = [];
        const read = async () => {
            let text = "";
            for await (const part of body?.pipeThrough(new TextDecoderStream()) ?? []) {
                const lines = (text + part).split("\n");
                text = lines.pop() ?? "";
                for (const line of lines) {
                    if (!line.includes('"tui.toast.show"')) continue;
                    shown.push(JSON.parse(line.slice("data:".length)).properties.message);
                }
            }
        };
        const reads = read().catch(() => undefined);
        const starting = (words: string) => shown.filter((message) => message.startsWith(words));
        return {
            starting,
            /** The test's own time ends the wait for one that does not come. */
            async comes(words: string) {
                while (starting(words).length === 0) await Bun.sleep(100);
                return starting(words)[0];
            },
            async end() {
                end.abort();
                await reads;
            },
        };
    }

    // The `false` that setup wrote while Eidnara could fold, and a daemon that can make no summary.
    const uncompacted = async () => {
        await home({ EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER: "1" });
        return start({ auto: false });
    };

    it("a session that nothing compacts is told ahead of its full window, and /compact then makes the room", async () => {
        const talk = await uncompacted();
        const { live } = product.peers;
        const heard = await notices();
        try {
            const id = await talk.open();
            live.conversationInputTokens = 3_000;
            for (let turn = 1; turn <= 4; turn += 1) await talk.prompt(`early ${turn}: ${BALLAST}`);
            expect(heard.starting("Nothing compacts")).toEqual([]);
            // Eidnara's threshold is a quarter of 30,000 tokens here.
            live.conversationInputTokens = 8_000;
            await talk.prompt("the turn that comes to the threshold");
            const told = await heard.comes("Nothing compacts");
            expect(told).toContain(`is false by ${join(env.configDir, "opencode.json")}.`);
            expect(told).toContain("Type /compact there now");
            const before = requestsFor(live, "anchored summary").length;
            await compact(id);
            await talk.prompt("the turn behind the summary");
            expect(requestsFor(live, "anchored summary").length - before).toBe(1);
            const last = requestsFor(live, "the turn behind the summary").at(-1)?.request?.messages;
            expect(last).not.toContain("early 1:");
            expect(heard.starting("Nothing compacts")).toHaveLength(1);
        } finally {
            await heard.end();
        }
    }, 300_000);

    it("behind a refusal for length /compact is refused as well, and the way that the notice names makes the summary", async () => {
        const talk = await uncompacted();
        const { live } = product.peers;
        const heard = await notices();
        try {
            const id = await talk.open();
            live.conversationInputTokens = 3_000;
            for (let turn = 1; turn <= 4; turn += 1) await talk.prompt(`short ${turn}: ${BALLAST}`);
            const fits = requestsFor(live, "short 4").at(-1)?.request?.messages.length ?? 0;
            live.windowCharacters = fits + BALLAST.length;
            await talk.prompt(`too long: ${BALLAST.repeat(4)}`);
            const told = await heard.comes("The model refused");
            expect(told).toContain("With /fork choose an earlier prompt");
            const asked = (answer: number) =>
                requestsFor(live, "anchored summary").filter(({ status }) => status === answer);
            const made = () => asked(200).length;
            const [before, refused] = [made(), asked(400).length];
            await compact(id);
            expect([made(), asked(400).length > refused]).toEqual([before, true]);

            const messages = await call(`${id}/message`);
            const users = messages.filter(
                ({ info }: { info: { role: string } }) => info.role === "user",
            );
            const fork = await call(`${id}/fork`, { messageID: users[4].info.id });
            await compact(fork.id);
            expect(made()).toBe(before + 1);
            await talk.reopen(fork.id);
            await talk.prompt("the turn in the fork");
            const last = requestsFor(live, "the turn in the fork").at(-1);
            expect(last?.status).toBe(200);
            expect(last?.request?.messages).not.toContain("short 1:");
        } finally {
            live.windowCharacters = Number.POSITIVE_INFINITY;
            await heard.end();
        }
    }, 300_000);
});
