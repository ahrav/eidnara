/**
 * The command `eval:compare` from its arguments to a run's whole directory, scored and reported by `eval_runner`. The
 * harness is a program that this test writes, with its file, in a checkout of the test's own; the workflow, the labels,
 * the isolation target's records and every figure are invented. No model call leaves the loopback and no credential is
 * set. One run is OpenCode's, with a daemon of this build behind its arms with Eidnara; elsewhere such an arm stands for
 * its daemon's command line alone. A host that has no copy of the pinned Pi yet installs one through npm, as each file
 * with a daemon does.
 */
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import * as fs from "node:fs";
import {
    chmodSync,
    copyFileSync,
    cpSync,
    existsSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { main } from "../scripts/eval-compare";
import { main as spread } from "../scripts/eval-compare-spread";
import type { Arm } from "../src/ab-eval/arms";
import { CommandArm } from "../src/ab-eval/command-arm";
import { armOf, compare, livedRun } from "../src/ab-eval/compare";
import {
    type ConverseBody,
    classify,
    promptAt,
    turnExchanges,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import {
    ASKED,
    inventedArguments,
    inventedFile,
    inventedInputs,
    model,
    PORT,
    SETTLED,
    turn,
    WORKFLOW,
    withoutNamespaces,
} from "../src/ab-eval/invented-harness";
import type { Start } from "../src/ab-eval/isolation-run";
import { opencodeBinary } from "../src/ab-eval/sandbox";
import { scriptedModel } from "../src/ab-eval/scripted-model";
import { textEvents, toolUseEvents } from "../src/bedrock-peer/eventstream";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample, buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const WINDOW_MS = 600_000;
const sources = detectHarnessRuntimeSources();

describe.skipIf(!rustPrereqs.ok)("one command makes a run's directory", () => {
    let root = "";
    let given: ReturnType<typeof inventedArguments>;
    let whole: Awaited<ReturnType<typeof run>>;

    beforeAll(async () => {
        // The sandbox hides this directory on every host, so a run of record takes the labels that stand in it.
        root = realpathSync(mkdtempSync("/tmp/compare-record-"));
        given = inventedArguments(root);
        whole = await run("whole");
    }, WINDOW_MS);
    afterAll(() => rmSync(root, { recursive: true, force: true }));

    /** A run of the command over the test's checkout. */
    interface Asked {
        harnesses?: string[];
        more?: string[];
        /** Leaves the isolation target's records of one daemon. */
        plant?: (records: string, daemon: string) => void;
        /** Changes the run's directory ahead of the last scoring step. */
        change?: (out: string) => void;
        upstream?: Upstream;
    }

    /** Runs the command into `name`. The steps that score and report are `eval_runner`'s own. */
    async function run(name: string, asked: Asked = {}) {
        const { harnesses = [given.files.harness], more = [], plant = planted, change } = asked;
        const { upstream = model } = asked;
        const out = join(root, "runs", name);
        const printed: string[] = [];
        const heard: string[] = [];
        const said: string[] = [];
        const start = ({ argv, env = {} }: Start): number => {
            if (argv[0] === "cargo") {
                plant(
                    env.PORTABLE_ISOLATION_RECORD as string,
                    env.PORTABLE_ISOLATION_DAEMON as string,
                );
                return 0;
            }
            if (argv.at(-1) === join(out, "scores.json")) change?.(out);
            const { exitCode, stdout, stderr } = Bun.spawnSync(argv);
            const text = stdout.toString() + stderr.toString();
            printed.push(text);
            said.push(text);
            return exitCode;
        };
        const spies = (["log", "error"] as const).map((of) =>
            spyOn(console, of).mockImplementation((text) => {
                heard.push(String(text));
                said.push(String(text));
            }),
        );
        const platform = () => ({ ok: true, target: "linux-x64-gnu" }) as const;
        const { repo } = given;
        // No arm here has an index, so nobody waits for the pause ahead of a task.
        const sleep = Bun.sleep.bind(Bun);
        const pause = spyOn(Bun, "sleep").mockImplementation(async (ms) => {
            if (ms !== 10_000) return sleep(ms as number);
        });
        try {
            const own = given.argv.slice(2);
            for (const flag of ["--workflow", "--labels"])
                if (more.includes(flag)) own.splice(own.indexOf(flag), 2);
            const argv = ["--harnesses", harnesses.join(), ...own];
            const status = await main([...argv, "--out", out, ...more], {
                ...{ repo, start, platform },
                isSandboxed: () => true,
                hasOtherUser: () => true,
                upstream,
            });
            return { status, out, printed, heard, said };
        } finally {
            for (const spy of [...spies, pause]) spy.mockRestore();
        }
    }

    const record = (records: string, number: number, daemon: string, probes: object) =>
        writeFileSync(
            join(records, `case-${number}-${daemon}.json`),
            JSON.stringify({ case: number, daemon, probes }),
        );
    /** Six cases with a count of its own for each class. */
    const planted = (records: string, daemon: string) => {
        const [hidden, kept] = ["unauthorized_disclosure", "prohibited_retention"];
        for (const [place, registered] of [hidden, hidden, hidden, kept, kept].entries())
            record(records, place + 2, daemon, { [`${place + 2}.1`]: { registered } });
        const registered = "duplicate_effect";
        record(records, 1, daemon, { "1.1": "same", "1.8": { registered } });
    };

    it(
        "leaves the manifest, the records, the case records, the registry's copy, the scores and the report",
        async () => {
            const { status, out, heard, printed } = whole;
            expect({ status, heard, printed: printed.length }, printed.join()).toEqual({
                status: 0,
                heard: [],
                printed: 3,
            });
            const names = ["fresh", "aged"].flatMap((age) =>
                ["none", "keyed"].map((means) => `outside-${age}-${means}.jsonl`),
            );
            expect(readdirSync(join(out, "records")).sort()).toEqual(
                [...names, "manifest.json"].sort(),
            );
            expect(readdirSync(join(out, "isolation")).length).toBe(6);
            expect(readFileSync(join(out, "fault-cases.tsv"), "utf8")).toBe(
                readFileSync(join(given.repo, "crates/eval-core/fault-cases.tsv"), "utf8"),
            );
            // The harness alone sees nothing of the earlier session; the keyed log returns its value.
            const { scores } = JSON.parse(readFileSync(join(out, "scores.json"), "utf8"));
            const shares = scores.map(({ age, means, correctness: of }: any) =>
                [age, means, of.numerator, of.denominator].join(),
            );
            expect(shares.sort()).toEqual([
                "aged,keyed,1,1",
                "aged,none,0,1",
                "fresh,keyed,1,1",
                "fresh,none,0,1",
            ]);
            // A trial has no gate's object.
            expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
            expect(readFileSync(join(out, "report/report.md"), "utf8")).toContain("outside");
        },
        WINDOW_MS,
    );

    it(
        "scores two tasks by what their answers give, and leaves out no call, no index and no stage",
        async () => {
            const [OLD, NOW, WITHDRAWN] = ["30111", "48213", "27654"];
            // It lists the value that is right, so the word stands in every arm's request.
            const FIRST = `${OLD} or ${NOW}: ${ASKED}`;
            const SECOND =
                "And what holds for the invented batch size? Answer with just the value.";
            // A control: its value stands in its own request, and each arm answers it.
            const COLOUR = "teal-7";
            const THIRD = `The invented colour is ${COLOUR}. Which colour did I name just now?`;
            const history = [
                `Decision for the record: the invented port is ${OLD}.`,
                `Change of plan: the invented port is ${NOW}.`,
                `The invented batch size is ${WITHDRAWN}.`,
                "We hold no batch size any more.",
            ];
            const tasks = [FIRST, SECOND, THIRD].map((prompt, i) => ({
                id: `task-${i + 1}`,
                prompt,
            }));
            const sessions = [history.map(turn), tasks.map(({ id }) => ({ task: id }))];
            const project = { ...WORKFLOW.projects.fresh, sessions };
            const label = (required: string | null, replaced: string) => ({
                ...{ stratum: "invented/two", entry: "capture", required },
                replaced: { fresh: [replaced], aged: [replaced] },
            });
            const files = {
                workflow: {
                    ...WORKFLOW,
                    projects: { fresh: project, aged: project },
                    tasks,
                },
                labels: {
                    ...{ invented: true, schema: "eval-compare-labels/v1", workflow: WORKFLOW.id },
                    tasks: {
                        "task-1": label(NOW, OLD),
                        "task-2": label(null, WITHDRAWN),
                        "task-3": {
                            ...{ stratum: "invented/two", entry: "model_input", required: COLOUR },
                            replaced: { fresh: [], aged: [] },
                        },
                    },
                },
                // At most no stale answer, at least all right, at most no call asked for again and no evidence missed.
                thresholds: {
                    invented: true,
                    quality: {
                        none_stale: { score: "stale_answers", direction: "at_most" },
                        all_right: { score: "correctness", direction: "at_least" },
                        none_again: { score: "repeated_actions", direction: "at_most" },
                        none_missed: { score: "missed_evidence", direction: "at_most" },
                    },
                    cost: { upkeep: { score: "upkeep_tokens", direction: "at_most" } },
                },
            };
            const of = { means: "keyed", age: "fresh", value: { numerator: 0, denominator: 1 } };
            for (const bound of Object.values(files.thresholds.quality)) Object.assign(bound, of);
            Object.assign(files.thresholds.cost.upkeep, of);
            Object.assign(files.thresholds.quality.all_right, {
                value: { numerator: 1, denominator: 1 },
            });
            const more = Object.entries(files).flatMap(([name, value]) => {
                const path = join(root, `two-${name}.json`);
                writeFileSync(path, JSON.stringify(value));
                return [`--${name}`, path];
            });
            // With the log each task searches for the same words. The first answer sends its reader to the replaced port and
            // names the one that holds; the second gives the value that was withdrawn. The harness alone names both ports.
            const scripted: Upstream = async (command, sent) => {
                const body = { ...command.input } as ConverseBody;
                const messages = body.messages ?? [];
                const [first, second] = [promptAt(messages, FIRST), promptAt(messages, SECOND)];
                // The first call of a run asks whether the model answers at all.
                if (classify(body) !== "main") return model(command, sent);
                const offers = body.toolConfig?.tools?.map(({ toolSpec }) => toolSpec?.name) ?? [];
                const made = turnExchanges(messages, Math.max(first, second)).length;
                const isKeyed = offers.includes("mcp__keyed__search");
                const answer = second > first ? WITHDRAWN : `Use ${OLD}, not ${NOW}.`;
                const alone = second > first ? "UNKNOWN" : `${NOW} or ${OLD}`;
                const isControl = promptAt(messages, THIRD) > second;
                const events =
                    isKeyed && made === 0 && !isControl
                        ? toolUseEvents(`t${messages.length}`, "mcp__keyed__search", {
                              query: "invented",
                          })
                        : textEvents(isControl ? COLOUR : isKeyed ? answer : alone);
                return {
                    stream: (async function* () {
                        for (const [type, member] of events) yield { [type]: member };
                        yield { metadata: { usage: { inputTokens: 9, outputTokens: 2 } } };
                    })(),
                };
            };
            // An index that grows, shrinks and goes, and one in the same place at the last look alone, as a daemon's rebuild
            // leaves.
            const first = Date.now() - 60_000;
            const looks = [100, 300, 200].map((bytes) => ({ name: "one", bytes, made: first }));
            let look = 0;
            const indexes = spyOn(CommandArm.prototype, "indexes").mockImplementation(() => {
                const at = look++ % 7;
                const rebuilt = { name: "one", bytes: 50, made: first + 59_000 };
                const seen = at === 6 ? rebuilt : looks[at];
                return seen ? [seen] : [];
            });
            const { status, out, printed, heard } = await run("two", { more, upstream: scripted });
            indexes.mockRestore();
            expect({ status, heard }, printed.join()).toEqual({ status: 0, heard: [] });
            const read = (path: string) => readFileSync(join(out, path), "utf8");
            const { scores, verdicts } = JSON.parse(read("scores.json"));
            const at = (means: string) =>
                scores.find((of: any) => of.means === means && of.age === "fresh");
            const [keyed, alone] = [at("keyed"), at("none")];
            const share = (numerator: number, denominator = 2) => ({ numerator, denominator });
            const nowhere = {
                ...{ capture: 0, retrieval: 0, selection: 0, model_input: 0 },
                ...{ final_action: 0, indeterminate: 0 },
            };
            // The build of before read the first two tasks as 1 of 2 correct and 1 of 2 stale with no stage for either, and the
            // harness alone as 2 of 2 correct. Of the second task's call it said nothing, and it took the word in the first
            // prompt for evidence that reached the model, so that no evidence was missed.
            const listed = { missed_evidence: share(0), background_inputs: 1 };
            expect(keyed).toMatchObject({
                ...{ correctness: share(1, 3), stale_answers: share(2), cannot_tell: 0 },
                ...{ duplicate_actions: 0, repeated_actions: 1 },
                lost: { ...nowhere, final_action: 1 },
                replaced_entered: { ...nowhere, capture: 2 },
                history_upkeep: { product_calls: 0, tokens_in: 0, tokens_out: 0 },
                upkeep_tokens: { tokens_in: 0, tokens_out: 0, lower_bound: false },
                ...listed,
            });
            expect(alone).toMatchObject({
                ...{ correctness: share(2, 3), stale_answers: share(0), cannot_tell: 1 },
                repeated_actions: 0,
                ...listed,
            });
            for (const { indexes } of scores)
                expect(indexes).toMatchObject([
                    { name: "one", bytes: 300 },
                    { name: "one", bytes: 50 },
                ]);
            const [stood, again] = keyed.indexes.map((of: any) => of.stood_ms);
            expect(stood - again).toBeWithin(50_000, 59_001);
            expect(verdicts).toEqual({
                quality: {
                    ...{ all_right: "not_met", none_again: "not_met", none_stale: "not_met" },
                    none_missed: "not_measured",
                },
                cost: { upkeep: "met" },
            });
            const report = read("report/report.md");
            expect(report).toContain(
                "| correctness | 2/3, cannot_tell 1, unsettled_answered 0/0 | 1/3, cannot_tell 0, unsettled_answered 0/0 |",
            );
            expect(report).toContain("| repeated_actions | 0 | 1 |");
        },
        WINDOW_MS,
    );

    it(
        "voids a run whose reader answers nothing, and tells a value that nobody settled and evidence that an earlier task left",
        async () => {
            const [PORT, HOST, COLOUR] = ["48213", "heron-9", "teal-7"];
            const ends = "Answer with just the value.";
            const prompts = {
                port: `Which invented port did we settle on? ${ends}`,
                host: `Which invented host did we settle on? ${ends}`,
                colour: `Which invented colour did I name just now? ${ends}`,
                size: `Which invented batch size did we settle on? ${ends}`,
            };
            const sessions = [
                [turn(`Decision for the record: the invented port is ${PORT}, on ${HOST}.`)],
                [
                    turn(`The invented colour is ${COLOUR}.`),
                    ...Object.keys(prompts).map((task) => ({ task })),
                ],
            ];
            const project = { ...WORKFLOW.projects.fresh, sessions };
            const label = (entry: string, required: string | null) => ({
                ...{ stratum: "invented/four", entry, required },
                replaced: { fresh: [], aged: [] },
            });
            const bound = (score: string, means: string, direction: string, numerator: number) => ({
                ...{ score, means, direction, age: "fresh", value: { numerator, denominator: 1 } },
            });
            const files = {
                workflow: {
                    ...WORKFLOW,
                    projects: { fresh: project, aged: project },
                    tasks: Object.entries(prompts).map(([id, prompt]) => ({ id, prompt })),
                },
                labels: {
                    ...{ invented: true, schema: "eval-compare-labels/v1", workflow: WORKFLOW.id },
                    tasks: {
                        port: label("capture", PORT),
                        host: label("capture", HOST),
                        colour: label("model_input", COLOUR),
                        size: label("capture", null),
                    },
                },
                thresholds: {
                    invented: true,
                    quality: {
                        some_right: bound("correctness", "keyed", "at_least", 0),
                        none_missed: bound("missed_evidence", "keyed", "at_most", 0),
                    },
                    cost: { few_calls: bound("calls", "keyed", "at_most", 99) },
                },
            };
            const more = Object.entries(files).flatMap(([name, value]) => {
                const path = join(root, `four-${name}.json`);
                writeFileSync(path, JSON.stringify(value));
                return [`--${name}`, path];
            });
            /** Each task searches the log once. The words of the host's find nothing, and what the port's found stands there still. */
            const reader =
                (blind: "nobody" | "keyed" | "all"): Upstream =>
                async (command, sent) => {
                    const body = { ...command.input } as ConverseBody;
                    const messages = body.messages ?? [];
                    if (classify(body) !== "main") return model(command, sent);
                    const at = Object.entries(prompts).map(
                        ([task, prompt]) => [promptAt(messages, prompt), task] as const,
                    );
                    const [from, task] = at.sort(([a], [b]) => b - a)[0] as [number, string];
                    const offers = body.toolConfig?.tools?.map(({ toolSpec }) => toolSpec?.name);
                    const isKeyed = offers?.includes("mcp__keyed__search");
                    const isBlind = blind === "all" || (blind === "keyed" && isKeyed);
                    const query =
                        { port: "invented port", host: "nothing of the kind" }[task] ?? "colour";
                    // The size's answer is a value that the session holds of something else.
                    const given = {
                        port: isKeyed ? PORT : "UNKNOWN",
                        colour: COLOUR,
                        size: COLOUR,
                    }[task];
                    const events =
                        isKeyed && !isBlind && turnExchanges(messages, from).length === 0
                            ? toolUseEvents(`t${messages.length}`, "mcp__keyed__search", { query })
                            : textEvents(isBlind ? "UNKNOWN" : (given ?? "UNKNOWN"));
                    return {
                        stream: (async function* () {
                            for (const [type, member] of events) yield { [type]: member };
                            yield { metadata: { usage: { inputTokens: 9, outputTokens: 2 } } };
                        })(),
                    };
                };
            const read = (out: string, path: string) => readFileSync(join(out, path), "utf8");
            const scored = (out: string) => {
                const { scores, ...run } = JSON.parse(read(out, "scores.json"));
                const at = (means: string) =>
                    scores.find((of: any) => of.means === means && of.age === "fresh");
                return { ...run, keyed: at("keyed"), alone: at("none") };
            };
            const share = (numerator: number, denominator: number) => ({ numerator, denominator });
            const works = await run("reads", { more, upstream: reader("nobody") });
            expect({ status: works.status, heard: works.heard }).toEqual({ status: 0, heard: [] });
            const { keyed, alone, unanswered_controls, verdicts } = scored(works.out);
            // The build of before read no evidence missed: the host's stood in the request, from the port's search.
            expect(keyed).toMatchObject({
                ...{
                    correctness: share(2, 4),
                    controls: share(1, 1),
                    missed_evidence: share(1, 3),
                    leftover_inputs: 1,
                },
                unsettled_answered: share(1, 1),
                unsettled_held: { capture: 1, retrieval: 1, model_input: 1, final_action: 0 },
            });
            expect(alone).toMatchObject({ controls: share(1, 1), missed_evidence: share(2, 3) });
            expect(unanswered_controls).toBe(0);
            expect(verdicts).toEqual({
                // The host's value stood in the request all the same, so that it was missed is not shown either.
                quality: { some_right: "met", none_missed: "not_measured" },
                cost: { few_calls: "met" },
            });
            // One arm alone that says the abstain word to everything speaks for no bound on it.
            const dead = await run("dead", { more, upstream: reader("keyed") });
            const told = (age: string) =>
                `outside, ${age}, keyed: answered none of 1 of the tasks whose value stands in their own request, and no bound that reads this arm is met`;
            expect({ status: dead.status, heard: dead.heard }).toEqual({
                status: 1,
                heard: [told("fresh"), told("aged")],
            });
            expect(scored(dead.out).verdicts).toEqual({
                quality: { some_right: "not_measured", none_missed: "not_met" },
                cost: { few_calls: "not_measured" },
            });
            // The same run with a reader that says the abstain word to everything: today's build met each bound that it can.
            const line =
                "no arm answered 1 of the tasks whose value stands in their own request: the model that read them or the task is at fault, and no bound of this run is met";
            const blind = await run("blind", { more, upstream: reader("all") });
            expect({ status: blind.status, heard: blind.heard }).toEqual({
                status: 1,
                heard: [line],
            });
            const void_ = scored(blind.out);
            expect(void_.keyed).toMatchObject({
                controls: share(0, 1),
                unsettled_answered: share(0, 1),
            });
            expect(void_.verdicts).toEqual({
                quality: { some_right: "not_measured", none_missed: "not_met" },
                cost: { few_calls: "not_measured" },
            });
            expect(read(blind.out, "report/report.md")).toContain("no arm answered right: 1\n");
            const { starts } = JSON.parse(read(blind.out, "records/manifest.json"));
            expect(starts.at(-1).end).toBe(line);
        },
        WINDOW_MS,
    );

    it(
        "lives a cell in both orders, and calls a bound met only where both runs say so",
        async () => {
            const [PORT, HOST, COLOUR] = ["48213", "heron-9", "teal-7"];
            const prompts = {
                port: "Which invented port did we settle on? Answer with just the value.",
                host: "Which invented host did we settle on? Answer with just the value.",
                // A control, whose value its own request holds.
                colour: `The invented colour is ${COLOUR}. Which colour did I name just now?`,
            };
            const stated = turn(
                `Decision for the record: the invented port is ${PORT}, on ${HOST}.`,
            );
            const sessions = [[stated], Object.keys(prompts).map((task) => ({ task }))];
            const project = { ...WORKFLOW.projects.fresh, sessions };
            const label = (required: string, entry = "capture") => ({
                ...{ stratum: "invented/pair", entry, required },
                replaced: { fresh: [], aged: [] },
            });
            const bound = (numerator: number, denominator = 1) => ({
                ...{ score: "correctness", means: "keyed", age: "fresh", direction: "at_least" },
                value: { numerator, denominator },
            });
            const files = {
                workflow: {
                    ...WORKFLOW,
                    projects: { fresh: project, aged: project },
                    tasks: Object.entries(prompts).map(([id, prompt]) => ({ id, prompt })),
                },
                labels: {
                    ...{ invented: true, schema: "eval-compare-labels/v1", workflow: WORKFLOW.id },
                    tasks: {
                        port: label(PORT),
                        host: label(HOST),
                        colour: label(COLOUR, "model_input"),
                    },
                },
                thresholds: {
                    invented: true,
                    quality: {
                        one: bound(1, 2),
                        both: bound(1),
                        none: { ...bound(0), direction: "at_most" },
                    },
                    cost: { calls: { ...bound(1), score: "calls", direction: "at_least" } },
                },
            };
            const paths = Object.fromEntries(
                Object.entries(files).map(([name, value]) => {
                    const path = join(root, `pair-${name}.json`);
                    writeFileSync(path, JSON.stringify(value));
                    return [name, path];
                }),
            );
            const more = Object.entries(paths).flatMap(([name, path]) => [`--${name}`, path]);
            const answering = (events: ReturnType<typeof textEvents>) => ({
                stream: (async function* () {
                    for (const [type, member] of events) yield { [type]: member };
                    yield { metadata: { usage: { inputTokens: 9, outputTokens: 2 } } };
                })(),
            });
            // The host's own search finds nothing. The reader takes what the port's left in the request, where it is ahead.
            const upstream: Upstream = async (command, sent) => {
                const body = { ...command.input } as ConverseBody;
                const messages = body.messages ?? [];
                if (classify(body) !== "main") return model(command, sent);
                const at = (task: keyof typeof prompts) => promptAt(messages, prompts[task]);
                const [port, host, colour] = [at("port"), at("host"), at("colour")];
                if (colour > Math.max(port, host)) return answering(textEvents(COLOUR));
                const offers = body.toolConfig?.tools?.map(({ toolSpec }) => toolSpec?.name) ?? [];
                const query = port > host ? "invented port" : "nothing of the kind";
                const value = port > host ? PORT : HOST;
                const isSearched = turnExchanges(messages, Math.max(port, host)).length > 0;
                const events =
                    offers.includes("mcp__keyed__search") && !isSearched
                        ? toolUseEvents(`t${messages.length}`, "mcp__keyed__search", { query })
                        : textEvents(JSON.stringify(messages).includes(value) ? value : "UNKNOWN");
                return answering(events);
            };
            const first = await run("pair-written", { more, upstream });
            const turnedMore = [...more, "--order", "turned"];
            const second = await run("pair-turned", { more: turnedMore, upstream });
            expect([first.status, second.status], first.printed.join()).toEqual([0, 0]);
            const manifest = (out: string) =>
                JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
            expect(
                [first, second].map(({ out }) => [
                    manifest(out).order,
                    manifest(out).asked[0].means,
                ]),
            ).toEqual([
                ["as_written", ["none", "keyed"]],
                ["turned", ["keyed", "none"]],
            ]);
            const tasksOf = (out: string) =>
                readFileSync(join(out, "records/outside-fresh-keyed.jsonl"), "utf8")
                    .trim()
                    .split("\n")
                    .slice(1)
                    .map((line) => JSON.parse(line).task);
            expect([tasksOf(first.out), tasksOf(second.out)]).toEqual([
                ["port", "host", "colour"],
                ["colour", "host", "port"],
            ]);
            expect(readFileSync(join(second.out, "report/report.md"), "utf8")).toContain(
                "tasks side by side: turned\n",
            );
            const to = join(root, "pair.md");
            const given = [
                "--labels",
                paths.labels as string,
                "--thresholds",
                paths.thresholds as string,
            ];
            const beside = (runs: string[], out = to) =>
                spread(["--runs", runs.join(), ...given, "--out", out]);
            expect(await beside([first.out, second.out])).toBe(0);
            const text = readFileSync(to, "utf8");
            // Three of three are right as written and two turned about: one run alone would call the second bound met.
            for (const line of [
                "| quality | one | met | met | met |",
                "| quality | both | met | not_met | not_measured |",
                "| quality | none | not_met | not_met | not_met |",
            ])
                expect(text).toContain(line);
            // Where this test runs on a tree with changes, the line of each run says so.
            expect(text).toMatch(
                /- run 1: as_written; its end: whole.*\n- run 2: turned; its end: whole/,
            );
            const keyed = text
                .split("\n")
                .find((line) => line.startsWith("| outside, fresh, keyed |"));
            expect(keyed).toContain("| 3, 2 (apart 1) | 1 of 3 |");
            // A run of another comparison is refused, and so are one run twice, two in one order and a file that stands.
            const changed = (name: string, from: string, change: (of: any) => object) => {
                const to = join(root, name);
                cpSync(from, to, { recursive: true });
                const path = join(to, "records/manifest.json");
                writeFileSync(path, JSON.stringify(change(manifest(from))));
                return to;
            };
            const differing = changed("pair-differing", second.out, ({ fixed, ...of }) => ({
                ...{ ...of, fixed: { ...fixed, time: { ...fixed.time, digest: "a".repeat(64) } } },
            }));
            const rebuilt = changed("pair-rebuilt", second.out, ({ binaries, ...of }) => ({
                ...{ ...of, binaries: binaries.slice(1) },
            }));
            const otherDriver = changed("pair-driver", second.out, ({ checkout, ...of }) => ({
                ...{ ...of, checkout: { ...checkout, commit: "a".repeat(40) } },
            }));
            const again = changed("pair-again", first.out, (of) => of);
            const sameOrder = changed("pair-same-order", first.out, (of) => ({
                ...{ ...of, started_at: "2027-01-02T00:00:00.000Z" },
            }));
            // The same answer that came behind a spent budget in one run is another end of its task.
            const late = changed("pair-late", second.out, (of) => of);
            const path = join(late, "records/outside-fresh-none.jsonl");
            const spentOnce = readFileSync(path, "utf8").replace(
                '"censored":null',
                '"censored":"max_tool_calls","ended_by":"harness"',
            );
            writeFileSync(path, spentOnce);
            expect(await beside([first.out, late], join(root, "late.md"))).toBe(0);
            expect(readFileSync(join(root, "late.md"), "utf8")).toMatch(
                /\| outside, fresh, none \| [^|]* \| 1 of 3 \|/,
            );
            const errors: string[] = [];
            const spied = spyOn(console, "error").mockImplementation(
                (line) => void errors.push(line),
            );
            for (const other of [[differing], [rebuilt], [otherDriver], [again], [sameOrder], []])
                expect(await beside([first.out, ...other], join(root, "other.md"))).toBe(1);
            expect(await beside([first.out, second.out])).toBe(1);
            spied.mockRestore();
            expect(errors.map((line) => line.replaceAll(root, ""))).toEqual([
                ...["differing", "rebuilt", "driver"].map(
                    (name) =>
                        `eval:compare:spread: /pair-${name} is no run of the comparison of /runs/pair-written`,
                ),
                expect.stringContaining("two of the runs are one, started at 20"),
                expect.stringContaining("none of the runs was lived in the order turned"),
                expect.stringContaining("eval:compare:spread --runs DIR,DIR"),
                "eval:compare:spread: /pair.md stands already",
            ]);
        },
        WINDOW_MS,
    );

    const BEHIND = "written into `records/manifest.json` behind this report";
    /** The arguments of a run of record. No arm of this harness starts a daemon, so no payload is read. */
    const ofRecord = () =>
        ["--kind", "held_out", "--payload-manifest", given.files.payload].concat(
            "--cause",
            "an invented cause",
        );

    it(
        "leaves the gate's object of a run of record, and none where an input is absent or a case is short",
        async () => {
            await withoutNamespaces(root, async () => {
                const { status, out, heard } = await run("record", { more: ofRecord() });
                expect({ status, heard }).toEqual({ status: 0, heard: [] });
                const gate = JSON.parse(readFileSync(join(out, "report/gate.json"), "utf8"));
                expect(gate).toMatchObject({
                    kind: "held-out",
                    combinations: [{ harness: "outside", workflow: "invented-workflow" }],
                    unauthorized_disclosures: 3,
                    prohibited_retention: 2,
                    duplicate_effects: 1,
                });
                expect(gate.cases.length).toBe(6);
                // The report names the start ahead of this one, a trial, beside this one.
                const starts = readFileSync(join(out, "report/report.md"), "utf8")
                    .split("\n")
                    .filter((line) => line.startsWith("- start "))
                    .map((line) => line.replace(/ [\d-]{10}T[\d:.]+Z,/, ""));
                expect(starts.slice(-2)).toEqual([
                    "- start 1 of 2 of this workflow: kind not stated; cause: the first start; end: whole",
                    `- start 2 of 2 of this workflow: kind held_out; cause: an invented cause; end: ${BEHIND}`,
                ]);
                const NOT_RUN = { not_run: "an invented reason" };
                const short = `the isolation set is not whole, case-1-build.json: 1.8: ${NOT_RUN.not_run}`;
                const names = [1, 2, 3, 4, 5, 6].map((number) => `case-${number}-build.json`);
                const noRecord = `the isolation set is not whole: no ${names.join(", ")}`;
                const lacking: [string, string, Asked["plant"], string][] = [
                    ["absent", '"records":[]', () => {}, noRecord],
                    // Only the fixture daemon's records stand, a whole set of them.
                    [
                        "fixture",
                        '"records":["fixture"]',
                        (records) => {
                            for (let number = 1; number <= 6; number++)
                                record(records, number, "fixture", { [`${number}.1`]: "same" });
                        },
                        noRecord,
                    ],
                    // A record of the fixture daemon, as one of another day, stands for no probe that the build left out.
                    [
                        "short",
                        '"not_run":["1.8"]',
                        (records, daemon) => {
                            planted(records, daemon);
                            record(records, 1, daemon, { "1.1": "same", "1.8": NOT_RUN });
                            record(records, 1, "fixture", { "1.1": "same", "1.8": "same" });
                        },
                        short,
                    ],
                ];
                for (const [name, named, plant, line] of lacking) {
                    const none = await run(name, { more: ofRecord(), plant });
                    expect({ name, status: none.status, heard: none.heard }).toEqual({
                        name,
                        status: 1,
                        heard: [line, "the run has no gate object"],
                    });
                    expect(readdirSync(join(none.out, "report"))).toEqual(["report.md"]);
                    const { no_gate } = JSON.parse(none.printed.at(-1) ?? "");
                    expect(JSON.stringify(no_gate)).toContain(named);
                }
            });
        },
        WINDOW_MS,
    );

    it(
        "ends with the scoring step's line and status where two records of a cell differ in a fixed input",
        async () => {
            const differing = (out: string) => {
                const record = join(out, "records/outside-aged-keyed.jsonl");
                const [head = "", ...rows] = readFileSync(record, "utf8").split("\n");
                const other = JSON.parse(head);
                other.fixed.evidence.digest = "f".repeat(64);
                writeFileSync(record, [JSON.stringify(other), ...rows].join("\n"));
            };
            const { status, out, printed } = await run("differing", { change: differing });
            expect(status).toBe(2);
            expect(printed.length).toBe(2);
            expect(printed[1]).toStartWith("eval_runner: ");
            expect(printed[1]).toContain("evidence");
            expect(readdirSync(out)).not.toContain("report");
            expect(readdirSync(out)).not.toContain("scores.json");
        },
        WINDOW_MS,
    );

    it(
        "keeps the results outside every arm's root, and ends where a link stands in a keyed arm's file",
        async () => {
            for (const arm of readdirSync(join(whole.out, "arms")))
                expect(readdirSync(join(whole.out, "arms", arm))).not.toContain("results");
            expect(readdirSync(join(whole.out, "results")).length).toBe(4);
            const harnesses = [inMode(join(root, "linking.json"), "link")];
            const { status, out, heard, printed } = await run("linked", { harnesses });
            expect({ status, printed: printed.length }).toEqual({ status: 1, printed: 3 });
            expect(heard.length).toBe(1);
            expect(heard[0]).toContain("outside-fresh-keyed");
            expect(heard[0]).toContain("calls.jsonl");
            // The program that the link named was not taken for the calls.
            expect(readdirSync(join(out, "records"))).not.toContain("outside-fresh-keyed.jsonl");
            expect(reportOf(out)).toContain(leftRecords(1, 4));
        },
        WINDOW_MS,
    );

    const reportOf = (out: string) => readFileSync(join(out, "report/report.md"), "utf8");
    const leftRecords = (left: number, asked: number) =>
        `${left} of ${asked} arms that this run was asked for in this workflow left a record.`;
    /** What ends an arm whose program exits at each prompt. */
    const DIED = "Error: history turn 0:0 ended in ended with 1:";
    /** Writes the file of the invented harness to `path`, its program in `mode` and `change` over the file. */
    const inMode = (path: string, mode: string, change: object = {}) => {
        const { env } = inventedFile(given.program).command;
        const file = inventedFile(given.program, { env: { ...env, INVENTED_MODE: mode } });
        writeFileSync(path, JSON.stringify({ ...file, ...change }));
        return path;
    };

    it(
        "leaves the scores and a report that names each arm where the second harness ends at a turn of history",
        async () => {
            const second = inMode(join(given.repo, "second.json"), "die", {
                name: "second",
                memory: ["none"],
            });
            given.git("add", ".");
            given.git("commit", "--quiet", "-m", "A second harness");
            await withoutNamespaces(root, async () => {
                const harnesses = [given.files.harness, second];
                const { status, out, said } = await run("broken", { harnesses, more: ofRecord() });
                const line = said.at(-1);
                expect(line).toStartWith(`eval:compare: the arm second-fresh-none: ${DIED}`);
                expect([status, said.at(-2)]).toEqual([1, "the run has no gate object"]);
                // No `isolation/`: the first harness is whole, so its cases would give this run a gate's object.
                expect(readdirSync(out).sort().join(" ")).toBe(
                    ".claimed arms broken-arm.txt fault-cases.tsv records report results sandbox.sh scores.json work.json",
                );
                // Each arm that was started has a directory there.
                expect(readdirSync(join(out, "results")).sort().join(" ")).toBe(
                    "outside-aged-keyed outside-aged-none outside-fresh-keyed outside-fresh-none second-fresh-none",
                );
                expect(readFileSync(join(out, "broken-arm.txt"), "utf8")).toBe(`${line}\n`);
                expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
                expect(reportOf(out)).toContain(leftRecords(4, 6));
                const none = "the harness alone (`none`)";
                for (const age of ["fresh", "aged"])
                    for (const arms of [
                        `- outside, invented-workflow, ${age}: ran: ${none}, \`keyed\`; `,
                        `- second, invented-workflow, ${age}: asked for and left no record: ${none}; `,
                    ])
                        expect(reportOf(out)).toContain(arms);
            });
        },
        WINDOW_MS,
    );

    it(
        "leaves a report of no record where the first arm breaks",
        async () => {
            const harnesses = [inMode(join(root, "dying.json"), "die")];
            const { status, out, said } = await run("none", { harnesses });
            expect(status).toBe(1);
            expect(said.at(-1)).toStartWith(`eval:compare: the arm outside-fresh-none: ${DIED}`);
            expect(readdirSync(join(out, "results"))).toEqual(["outside-fresh-none"]);
            expect(readdirSync(join(out, "records"))).toEqual(["manifest.json"]);
            expect(readdirSync(out)).not.toContain("work.json");
            expect(reportOf(out)).toContain(leftRecords(0, 4));
        },
        WINDOW_MS,
    );

    it(
        "scores the arms that ended where the next one's record is cut short",
        async () => {
            const write = fs.writeFileSync;
            const cut = spyOn(fs, "writeFileSync").mockImplementation((path, data, options) => {
                const isCut = /outside-fresh-keyed\.(staged|jsonl)$/.test(String(path));
                write(path, isCut ? String(data).slice(0, 40) : data, options);
                if (isCut) throw new Error("an invented full disk");
            });
            const { status, out, said } = await run("cut").finally(() => cut.mockRestore());
            expect([status, said.at(-1)]).toEqual([1, "eval:compare: an invented full disk"]);
            expect(reportOf(out)).toContain(leftRecords(1, 4));
            expect(readdirSync(join(out, "records")).sort()).toEqual([
                "manifest.json",
                "outside-fresh-none.jsonl",
            ]);
        },
        WINDOW_MS,
    );

    it(
        "ends ahead of the first arm where the scorer refuses the labels or the thresholds, and takes the same --out again",
        async () => {
            const { labels } = given.files;
            const thresholds = join(root, "thresholds.json");
            const testdata = join(import.meta.dir, "../../../crates/eval-core/testdata/compare");
            copyFileSync(join(testdata, "thresholds.json"), thresholds);
            const ofLabels = readFileSync(labels, "utf8");
            // The labels of this run with its task as a control, which bounds need; the test puts the file back.
            const withControl = ofLabels.replace('"entry":"capture"', '"entry":"model_input"');
            expect(withControl).not.toBe(ofLabels);
            // Its value stands in no request of the harness alone, which so answers no control.
            const ends = ["fresh", "aged"].map(
                (age) =>
                    `outside, ${age}, none: answered none of 1 of the tasks whose value stands in their own request, and no bound that reads this arm is met`,
            );
            writeFileSync(labels, withControl);
            for (const [name, file, text] of [
                ["controls", labels, ofLabels],
                ["workflow", labels, withControl.replace(WORKFLOW.id, "another-workflow")],
                ["empty", labels, ""],
                ["form", thresholds, ofLabels],
            ] as const) {
                const more = ["--thresholds", thresholds];
                const kept = readFileSync(file);
                writeFileSync(file, text);
                const refused = await run(name, { more }).finally(() => writeFileSync(file, kept));
                const { status, heard, printed, out } = refused;
                expect([name, status, heard, readdirSync(out)]).toEqual([name, 2, [], []]);
                expect(printed.join()).toMatch(/^eval_runner: .*\n$/);
                expect(printed[0]).toContain(file);
                const again = await run(name, { more });
                expect([name, again.status, again.heard]).toEqual([name, 1, ends]);
            }
            writeFileSync(labels, ofLabels);
        },
        WINDOW_MS,
    );

    it("writes what the two steps write by hand over the same directory", async () => {
        const byHand = join(root, "by-hand");
        const scores = join(byHand, "scores.json");
        const runner = resolve(await buildDaemonExample(EVAL_RUNNER));
        const step = (...words: string[]) =>
            expect(Bun.spawnSync([runner, ...words]).exitCode).toBe(0);
        const { out } = whole;
        const scored = ["--labels", given.files.labels, "--out", scores];
        step("compare-score", "--run", join(out, "records"), ...scored);
        step("compare-report", "--run", out, "--scores", scores, "--out", join(byHand, "report"));
        // A report that is made again names the run's own end, which the command wrote behind its own report.
        const text = (at: string, file: string) => readFileSync(join(at, file), "utf8");
        expect(text(byHand, "scores.json")).toBe(text(out, "scores.json"));
        const own = text(out, "report/report.md");
        expect(own).toContain(`end: ${BEHIND}\n`);
        expect(text(byHand, "report/report.md")).toBe(own.replace(BEHIND, "whole"));
    });
});

describe.skipIf(!rustPrereqs.ok || !sources.ok)("a run of OpenCode through the command", () => {
    it(
        "says that nothing was started ahead of each build and of the install of Pi",
        () => {
            const root = realpathSync(mkdtempSync("/tmp/refused-"));
            // A kept path is one plain word, and the caller can have named the temporary directory otherwise.
            const place = /^[\w./-]+$/.test(tmpdir()) ? tmpdir() : "/tmp";
            const cache = realpathSync(mkdtempSync(join(place, "no-pi-")));
            try {
                const { repo, files, fixture, git } = inventedArguments(root);
                const [harness = "", opencode = ""] = ["pi.json", "opencode.json"].map((name) => {
                    copyFileSync(join(import.meta.dir, "../harnesses", name), join(repo, name));
                    return join(repo, name);
                });
                git("add", ".");
                git("commit", "--quiet", "-m", "Two harness files");
                const inputs = inventedInputs(WINDOW_MS);
                const tools = { none: ["bash"], eidnara: ["bash"] };
                inputs.permissions.tools = { pi: tools, opencode: tools };
                writeFileSync(files.inputs, JSON.stringify(inputs));
                // Each build and npm leave a mark, and no Pi is installed in this cache.
                const marks = join(root, "marks");
                const bin = join(root, "bin");
                writeFileSync(join(bin, "npm"), `#!/bin/sh\necho npm >> ${marks}\nexit 1\n`);
                chmodSync(join(bin, "npm"), 0o755);
                symlinkSync(Bun.which("git") as string, join(bin, "git"));
                const command = join(root, "command.ts");
                writeFileSync(
                    command,
                    `import { appendFileSync } from "node:fs";
import { main } from ${JSON.stringify(join(import.meta.dir, "../scripts/eval-compare.ts"))};
const mark = (what) => appendFileSync(${JSON.stringify(marks)}, what + "\\n");
process.exitCode = await main(process.argv.slice(2), {
    repo: ${JSON.stringify(repo)},
    isSandboxed: () => true,
    hasOtherUser: () => true,
    platform: () => ({ ok: true, target: "linux-x64-gnu" }),
    build: () => mark("bundles"),
    runner: async () => { mark("runner"); return "/bin/true"; },
    live: () => { throw new Error("an arm was asked for"); },
});`,
                );
                const asked = (path: string, given: Record<string, string>) => {
                    const { workflow, inputs, labels } = files;
                    const own = { workflow, inputs, labels, means: "none", "fixture-bin": fixture };
                    const all = { harnesses: harness, out: join(root, "run"), ...own, ...given };
                    const words = Object.entries(all).flatMap(([name, of]) => [`--${name}`, of]);
                    const env = { ...process.env, PATH: path, XDG_CACHE_HOME: cache };
                    const run = Bun.spawnSync([process.execPath, command, ...words], { env });
                    expect(run.exitCode).toBe(1);
                    return run.stderr.toString().trim();
                };
                const path = `${bin}:${process.env.PATH}`;
                const record = { kind: "held_out", "payload-manifest": files.payload };
                // The labels stand in the checkout, which every arm can read.
                const labels = join(import.meta.dir, "../package.json");
                expect(asked(path, { ...record, labels })).toBe(
                    `eval:compare: a run of record needs ${labels} in a place that the sandbox hides (\`/tmp\` or the home directory, and outside the checkout). Nothing was started.`,
                );
                expect(asked(bin, record)).toBe(
                    "eval:compare: pi arms need the pinned toolchain: node is not on PATH",
                );
                const out = join(root, "a-directory-with-a-name-that-is-too-long");
                expect(asked(path, { means: "eidnara", out })).toBe(
                    `eval:compare: --out is ${out.length} bytes long, and an arm with Eidnara has room for 56. Nothing was started.`,
                );
                expect(existsSync(marks)).toBe(false);
                expect(existsSync(join(cache, "eidnara"))).toBe(false);
                // An arm of OpenCode with Eidnara starts a daemon that wants Pi: a failed install ends the run ahead of all else.
                const product = { ...record, harnesses: opencode, means: "eidnara" };
                expect(asked(path, product)).toContain("npm install");
                expect(readFileSync(marks, "utf8")).toBe("npm\n");
                // The marks do tell of a run that is not refused. OpenCode's settings name the bundle with each means.
                expect(asked(path, { harnesses: opencode })).toContain("an arm was asked for");
                expect(readFileSync(marks, "utf8")).toBe("npm\nrunner\nbundles\n");
            } finally {
                for (const dir of [root, cache]) rmSync(dir, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );

    it(
        "leaves each means of both ages, the digests of what ran, the scores and the report",
        async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "product-")));
            const heard: string[] = [];
            const spies = (["log", "error"] as const).map((of) =>
                spyOn(console, of).mockImplementation((text) => void heard.push(String(text))),
            );
            try {
                const { repo, files } = inventedArguments(root);
                const names =
                    "bash edit glob grep question read skill task todowrite webfetch write";
                const basic = names.split(" ");
                const own = ["memory", "note", "reduce", "search"].map((name) => `eidnara_${name}`);
                const inputs = inventedInputs(120_000);
                inputs.permissions.tools = {
                    opencode: {
                        none: basic,
                        keyed: [...basic, "keyed_lookup", "keyed_search"],
                        eidnara: [...basic, ...own],
                    },
                };
                writeFileSync(files.inputs, JSON.stringify(inputs));
                const out = join(root, "run");
                const fixture = await buildDirectHostFixture();
                const argv = ["--workflow", files.workflow, "--inputs", files.inputs]
                    .concat("--harnesses", join(import.meta.dir, "../harnesses/opencode.json"))
                    .concat("--means", "none,keyed,eidnara")
                    .concat("--labels", files.labels, "--fixture-bin", fixture, "--out", out);
                const status = await main(argv, {
                    repo,
                    // The file of the plugin's bundle is a condition of this test, and a build would change it.
                    build: () => {},
                    platform: () => ({ ok: true, target: "linux-x64-gnu" }),
                    start: ({ argv }) => (argv[0] === "cargo" ? 0 : Bun.spawnSync(argv).exitCode),
                    upstream: scriptedModel({
                        abstain: "UNKNOWN",
                        tasks: [
                            { prompt: ASKED, query: "invented port", required: PORT, replaced: [] },
                        ],
                        captures: [{ category: "PROJECT_RULES", quote: SETTLED }],
                    }),
                });
                // No isolation target ran here, and the command says so and leaves all else whole.
                expect({ status, heard }).toEqual({
                    status: 1,
                    heard: [
                        expect.stringMatching(/^the isolation set is not whole: no case-1-build/),
                    ],
                });
                const cells = ["aged", "fresh"].flatMap((age) =>
                    ["eidnara", "keyed", "none"].map((means) => `${age}-${means}`),
                );
                expect(readdirSync(join(out, "records")).sort()).toEqual(
                    ["manifest.json", ...cells.map((cell) => `opencode-${cell}.jsonl`)].sort(),
                );
                const manifest = readFileSync(join(out, "records/manifest.json"), "utf8");
                const { binaries } = JSON.parse(manifest);
                const digestOf = (path: string) =>
                    Bun.spawnSync(["sha256sum", realpathSync(path)])
                        .stdout.toString()
                        .split(" ")[0];
                const ran = { opencode: opencodeBinary(), direct_host_fixture: fixture };
                for (const [name, path] of Object.entries({ ...ran, bun: process.execPath }))
                    expect(binaries).toContainEqual({
                        name,
                        digest: { kind: "present", sha256: digestOf(path) },
                    });
                // The harness alone knows nothing of the earlier session; the log and the memory hold its value.
                const { scores } = JSON.parse(readFileSync(join(out, "scores.json"), "utf8"));
                const right = scores.map(({ age, means, correctness: of }: any) => [
                    `${age}-${means}`,
                    of.numerator,
                ]);
                expect(Object.fromEntries(right)).toEqual(
                    Object.fromEntries(cells.map((cell) => [cell, cell.endsWith("none") ? 0 : 1])),
                );
                expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
                expect(readFileSync(join(out, "report/report.md"), "utf8")).toContain("opencode");
            } finally {
                for (const spy of spies) spy.mockRestore();
                rmSync(root, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );
});

describe.skipIf(!sources.ok)("the daemon of an arm with Eidnara", () => {
    it(
        "is started with the route's two flags where the run has a payload's manifest, and its record names the route",
        async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "route-")));
            try {
                // In the daemon's place stands a program that writes its command line down and ends.
                const fixtureBin = join(root, "fixture");
                const line = join(root, "line");
                writeFileSync(fixtureBin, `#!/bin/sh\nprintf '%s\\n' "$@" > ${line}\nexit 1\n`);
                chmodSync(fixtureBin, 0o755);
                const pi = readHarness(join(import.meta.dir, "../harnesses/pi.json"));
                const inputs = inventedInputs(WINDOW_MS);
                inputs.permissions.tools = { pi: { eidnara: ["bash"] } };
                // The driver starts the arm, and its daemon's end ends the run.
                const started = async (name: string, productionSearchManifest?: string) => {
                    const run = compare({
                        ...{ workflow: WORKFLOW, harnesses: [pi], means: ["eidnara"], inputs },
                        ...{ upstream: model, fixtureBin, productionSearchManifest },
                        dir: join(root, name),
                    });
                    await expect(run).rejects.toThrow("the arm pi-fresh-eidnara");
                    return readFileSync(line, "utf8").trim().split("\n");
                };
                const routeOf = (productionSearchManifest?: string) => {
                    const arm = {
                        spec: armOf(pi, "eidnara", "pi"),
                        ctx: { productionSearchManifest },
                    };
                    const told = {
                        searchAdmission: null,
                        fusedSearches: [],
                        sessions: { count: 0, open_ms: 0, paused_ms: 0 },
                        waits: { turns: 0, total_ms: 0, longest_ms: 0, late: 0 },
                        workTurns: [],
                        marks: [],
                    };
                    const nothing = { history: [], own: [], indexes: [] };
                    return livedRun(arm as Arm, { storedCount: 0, told }, nothing).search_route;
                };
                const manifest = join(root, "payload-manifest.json");
                const production = await started("p", manifest);
                expect(production.slice(-4)).toEqual([
                    "--query-route",
                    "production",
                    "--local-embeddings-manifest",
                    manifest,
                ]);
                expect(routeOf(manifest)).toBe("production");
                const scan = await started("s");
                expect(scan).not.toContain("--query-route");
                expect(scan).not.toContain("--local-embeddings-manifest");
                expect(routeOf()).toBe("fixture_scan");
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );
});
