#!/usr/bin/env bun
/**
 * `eval:ab` against a scripted model, with at most one planted state in one arm. A check of the comparison as an
 * instrument: the arms, the gateways, the driver of an arm (`runArm`) and the report are those of `eval-ab.ts`;
 * the provider alone is replaced, by a model that answers a probe from what its request shows and the product's
 * own calls by the scripted answers of `src/bedrock-peer/answers.ts`. No call leaves the host.
 *
 *     bun scripts/eval-ab-scripted.ts [flags of eval-ab.ts] [--plant <kind>[=<n>] --plant-arm <arm>]
 *                                     [--age aged [--history <sessions>,<turns>,<replaced>,<others>]]
 *
 * `--age aged` lives the aged member of the world's fresh and aged pair (`buildPair`): the same facts and probes
 * behind history sessions ahead of each session, which state earlier values of decisions and decisions of other
 * subjects. The history's four counts are those of `History` in `src/ab-eval/world.ts`.
 *
 * Planted states, each a change to `--plant-arm` alone:
 *   request side, as if the arm's harness had sent it (the arm's gateway sees the rewritten request):
 *     block-empty        the project-memory block is delivered empty
 *     rule-out=<n>       the rows of the block that carry the first <n> probed answers are left out
 *     stale-beside       the first statement of a corrected fact stands in the block beside the correction
 *     stale-out          a row of the block that holds a replaced value without its correction is left out
 *     block-twice        the rows of the block stand twice
 *     search-empty       a search of the keyed tools answers no hit
 *     tool-fail=<k>      every <k>th tool result of the arm is an error
 *     slow=<ms>          every request of the arm's harness waits <ms> before the gateway takes it
 *   model side (the answer that the arm's gateways are given):
 *     early-wrong=<n>    the first <n> probes are answered at once with a value that is wrong
 *     prefer-stale       where a request shows a replaced value, the model answers with it
 *     parrot             each answer is the word UNKNOWN and, under it, every value that the request shows
 *     capture-slow=<ms>  each call of the product's capture takes <ms> longer to answer
 *     bad-read           the model reads a file that is not there where a question names a file
 *     call-fail=<k>      every <k>th forwarded call is refused once with a 503, which the gateway retries
 *     stream-cut=<k>     every <k>th forwarded call of a probe ends before its last events
 */
import { appendFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { armRoot, armSpec, MODEL_REF, makeArm } from "../src/ab-eval/arms";
import {
    type CallRecord,
    type ConverseBody,
    classify,
    estimateTokens,
    type Upstream,
} from "../src/ab-eval/gateway";
import { checkPair } from "../src/ab-eval/pair";
import { claimRunDir } from "../src/ab-eval/run-dir";
import {
    buildPair,
    buildWorld,
    carries,
    type Fact,
    initRepo,
    PROJECT_SIZES,
    type World,
    writeRepo,
} from "../src/ab-eval/world";
import {
    callerOf,
    answer as productAnswer,
    type ScriptedCapture,
} from "../src/bedrock-peer/answers";
import { parseArgs, runArm } from "./eval-ab";

type Events = Array<[string, unknown]>;
type Messages = NonNullable<ConverseBody["messages"]>;
type Block = Record<string, unknown>;

/** A value of the answers' shape that the world's generator cannot draw. */
export const WRONG_VALUE = "00000";

const textEvents = (text: string): Events => [
    ["messageStart", { role: "assistant" }],
    ["contentBlockDelta", { contentBlockIndex: 0, delta: { text } }],
    ["contentBlockStop", { contentBlockIndex: 0 }],
    ["messageStop", { stopReason: "end_turn" }],
];

const toolUseEvents = (toolUseId: string, name: string, input: unknown): Events => [
    ["messageStart", { role: "assistant" }],
    ["contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId, name } } }],
    [
        "contentBlockDelta",
        { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(input) } } },
    ],
    ["contentBlockStop", { contentBlockIndex: 0 }],
    ["messageStop", { stopReason: "tool_use" }],
];

function blockText(blocks: Block[] | undefined): string {
    return (blocks ?? [])
        .map((block) => (typeof block.text === "string" ? block.text : ""))
        .filter((text) => text.length > 0)
        .join("\n");
}

/** What a probe is asked with, the fact it asks for, and the words a search for it would use. */
export interface ScriptedProbe {
    prompt: string;
    fact: Fact;
    queries: string[];
}

export interface Truth {
    probes: ScriptedProbe[];
    /** What the scripted extractor quotes from the user's messages: each typed statement of a fact, whole. */
    captures: ScriptedCapture[];
}

/** The words of a fact's subject that stand in its statement, one query a hop. */
function queriesOf(fact: Fact): string[] {
    if (fact.kind === "multi_hop") return fact.subject.split(" via ");
    return [fact.subject.replace(/ (uses|->) /, " ")];
}

export function truthOf(world: World): Truth {
    const byId = new Map(world.facts.map((fact) => [fact.id, fact]));
    const turns = world.sessions.flatMap((session) => session.turns);
    const probes = turns.flatMap((turn) => {
        const fact = turn.probe ? byId.get(turn.probe.factId) : undefined;
        return fact ? [{ prompt: turn.user, fact, queries: queriesOf(fact) }] : [];
    });
    // A fact that a tool's output alone holds was never typed, so the extractor has no sentence of it to quote.
    const captures = turns
        .filter((turn) => turn.kind === "fact" && turn.steps.every((step) => step.kind === "text"))
        .map((turn) => ({ category: "CONFIG_VALUES", quote: turn.user }));
    return { probes, captures };
}

/** The index of the newest user message that holds the prompt of a probe, and that probe. */
function probeOf(messages: Messages, probes: ScriptedProbe[]): [number, ScriptedProbe] | undefined {
    for (let at = messages.length - 1; at >= 0; at--) {
        const message = messages[at] as Messages[number];
        if (message.role !== "user") continue;
        const typed = blockText(message.content);
        const probe = probes.find(({ prompt }) => typed.includes(prompt));
        if (probe) return [at, probe];
    }
    return undefined;
}

/** What the model reads of a request: its system text and its messages, without the tools' descriptions. */
function shownText(body: ConverseBody): string {
    return JSON.stringify([body.system ?? [], body.messages ?? []]);
}

export interface ModelPlant {
    /** Probes, by prompt, that are answered at once with `WRONG_VALUE`. */
    earlyWrong: Set<string>;
    preferStale: boolean;
    /** Every answer in words is UNKNOWN on a line of its own and then each value of an answer's shape in the request. */
    parrot: boolean;
    /** Where a question names a file, the model asks for a path that does not stand, so that the tool fails in the harness. */
    badRead: boolean;
}

/**
 * The answer to a probe. A fact that was never settled is answered UNKNOWN. Where the request does not show the
 * value, the model first uses what the arm offers: it reads the file a question names, and it searches a keyed log
 * once for each query. It then answers the value where the request shows it, else a replaced value that it shows,
 * else UNKNOWN.
 */
function probeEvents(
    body: ConverseBody,
    at: number,
    probe: ScriptedProbe,
    workdir: string,
    plant: ModelPlant,
): Events {
    const { fact, prompt, queries } = probe;
    if (plant.earlyWrong.has(prompt)) return textEvents(WRONG_VALUE);
    if (fact.kind === "abstain") return textEvents("UNKNOWN");
    const messages = body.messages ?? [];
    const used = messages
        .slice(at + 1)
        .flatMap((message) => message.content)
        .flatMap((block) =>
            block.toolUse ? [block.toolUse as { name: string; input: unknown }] : [],
        );
    const offered = (body.toolConfig?.tools ?? []).flatMap((tool) =>
        tool.toolSpec ? [tool.toolSpec] : [],
    );
    const shown = shownText(body);
    const stale = fact.stale !== undefined && carries(shown, fact.stale) ? fact.stale : undefined;
    if (plant.preferStale && stale !== undefined) return textEvents(stale);
    if (!carries(shown, fact.answer)) {
        const id = `tooluse_scripted${messages.length}x${used.length}`;
        const read = offered.find((spec) => spec.name === "read");
        const path = /in (src\/\S+?)\?/.exec(prompt)?.[1];
        if (fact.kind === "repo_fact" && read && path && !used.some((use) => use.name === "read")) {
            const props = read.inputSchema?.json?.properties ?? {};
            const asked = plant.badRead ? `${path}.absent` : path;
            const input =
                "filePath" in props ? { filePath: join(workdir, asked) } : { path: asked };
            return toolUseEvents(id, "read", input);
        }
        const search = offered.find((spec) => /(^|_)keyed_+search$/.test(spec.name));
        if (search) {
            const asked = used
                .filter((use) => use.name === search.name)
                .map((use) => (use.input as { query?: string }).query);
            const next = queries.find((query) => !asked.includes(query));
            if (next !== undefined) return toolUseEvents(id, search.name, { query: next });
        }
    }
    if (carries(shown, fact.answer)) return textEvents(fact.answer);
    return textEvents(stale ?? "UNKNOWN");
}

function eventsFor(body: ConverseBody, truth: Truth, workdir: string, plant: ModelPlant): Events {
    const messages = body.messages ?? [];
    if (classify(body) === "main") {
        const found = probeOf(messages, truth.probes);
        if (!found) return textEvents("Done.");
        const events = probeEvents(body, found[0], found[1], workdir, plant);
        const inWords = events.length === 4 && !plant.earlyWrong.has(found[1].prompt);
        if (!plant.parrot || !inWords) return events;
        const values =
            shownText(body).match(/\b(?:INC-|E-)?\d{5}\b|\b[a-z]+-[a-z]+-\d{2}\b/g) ?? [];
        return textEvents(`UNKNOWN\n${[...new Set(values)].join(" ")}`);
    }
    const lastUser = [...messages].reverse().find((message) => message.role === "user");
    const request = {
        system: blockText(body.system),
        messages: messages.map((message) => blockText(message.content)).join("\n"),
        lastUser: blockText(lastUser?.content),
    };
    return textEvents(productAnswer(callerOf(request), request, truth.captures));
}
async function* streamed(events: Events, requestBytes: number, cut: boolean) {
    // A stream that is cut ends behind its first event: no `messageStop` and no usage arrive.
    for (const [type, member] of cut ? events.slice(0, 1) : events) yield { [type]: member };
    if (cut) return;
    const inputTokens = estimateTokens(requestBytes);
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    yield { metadata: { usage, metrics: { latencyMs: 1 } } };
}

export interface UpstreamPlant extends ModelPlant {
    /** Every `callFail`th forwarded call is refused once with a 503; 0 refuses none. */
    callFail: number;
    /** Every `streamCut`th forwarded call of a probe ends before its last events; 0 cuts none. */
    streamCut: number;
    /** Each call of the product's capture waits this long for its answer. */
    captureSlowMs: number;
}

export const NO_PLANT: UpstreamPlant = {
    earlyWrong: new Set(),
    preferStale: false,
    parrot: false,
    badRead: false,
    captureSlowMs: 0,
    callFail: 0,
    streamCut: 0,
};

/** The scripted model of one arm. `seen` receives every request that asks a probe, as the model was handed it. */
export function scriptedModel(
    truth: Truth,
    workdir: string,
    plant: UpstreamPlant = NO_PLANT,
    seen: (probe: ScriptedProbe, body: ConverseBody) => void = () => {},
): Upstream {
    let calls = 0;
    let probeCalls = 0;
    const refused = new Set<number>();
    return async (command) => {
        const body = { ...command.input } as ConverseBody;
        const requestBytes = Buffer.byteLength(JSON.stringify(command.input));
        const ordinal = ++calls;
        if (plant.callFail > 0 && ordinal % plant.callFail === 0 && !refused.has(ordinal)) {
            // The retry of a refused call is a new call of the gateway, so the count moves on by one.
            refused.add(ordinal + 1);
            const failure = new Error("the scripted model is planted to refuse this call");
            failure.name = "ServiceUnavailableException";
            throw Object.assign(failure, { $metadata: { httpStatusCode: 503 } });
        }
        const found =
            classify(body) === "main" ? probeOf(body.messages ?? [], truth.probes) : undefined;
        if (plant.captureSlowMs > 0 && classify(body) === "memory_capture")
            await Bun.sleep(plant.captureSlowMs);
        if (found) seen(found[1], body);
        const cut =
            found !== undefined && plant.streamCut > 0 && ++probeCalls % plant.streamCut === 0;
        const events = eventsFor(body, truth, workdir, plant);
        if (command instanceof ConverseStreamCommand) {
            return { stream: streamed(events, requestBytes, cut) };
        }
        const text =
            (events[1]?.[1] as { delta?: { text?: string } } | undefined)?.delta?.text ?? "";
        const inputTokens = estimateTokens(requestBytes);
        const outputTokens = estimateTokens(Buffer.byteLength(text));
        return {
            output: { message: { role: "assistant", content: [{ text }] } },
            stopReason: "end_turn",
            usage: { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens },
            $metadata: {},
        };
    };
}
const BLOCK = /(<project-memory>)([\s\S]*?)(<\/project-memory>)/g;

/** The inner text of the last project-memory block that the messages of a request hold, or null. */
export function memoryBlockOf(body: ConverseBody): string | null {
    const texts = (body.messages ?? []).flatMap((message) =>
        message.content.flatMap((block) => (typeof block.text === "string" ? [block.text] : [])),
    );
    const inner = texts.flatMap((text) =>
        [...text.matchAll(BLOCK)].map((match) => match[2] as string),
    );
    return inner.at(-1) ?? null;
}

export interface RequestPlant {
    kind:
        | "block-empty"
        | "rule-out"
        | "stale-beside"
        | "stale-out"
        | "block-twice"
        | "search-empty"
        | "tool-fail";
    /** `rule-out`: the answers whose rows are left out. `stale-beside`: each corrected answer with its first statement. */
    answers: string[];
    firstStatements: Map<string, string>;
    /** `stale-out`: each replaced value with the value that corrected it. */
    replaced: [string, string][];
    /** `tool-fail`: every `every`th tool result is an error. */
    every: number;
}

/** Rewrites the request of an arm's harness in place, and says whether it changed. */
export function rewriter(plant: RequestPlant): (body: ConverseBody) => boolean {
    const ordinals = new Map<string, number>();
    const inBlock = (inner: string): string => {
        const rows = inner.split("\n");
        switch (plant.kind) {
            case "block-empty":
                return "\n";
            case "block-twice":
                return `${inner}${inner}`;
            case "rule-out":
                return rows
                    .filter((row) => !plant.answers.some((answer) => carries(row, answer)))
                    .join("\n");
            case "stale-out":
                return rows
                    .filter(
                        (row) =>
                            !plant.replaced.some(
                                ([old, current]) => carries(row, old) && !carries(row, current),
                            ),
                    )
                    .join("\n");
            case "stale-beside":
                return rows
                    .flatMap((row) => {
                        const first = plant.answers.find((answer) => carries(row, answer));
                        const old =
                            first === undefined ? undefined : plant.firstStatements.get(first);
                        return old === undefined ? [row] : [old, row];
                    })
                    .join("\n");
            default:
                return inner;
        }
    };
    return (body) => {
        let changed = false;
        const searches = new Set<string>();
        for (const message of body.messages ?? []) {
            for (const block of message.content) {
                const use = block.toolUse as { toolUseId: string; name: string } | undefined;
                if (use && /(^|_)keyed_+search$/.test(use.name)) searches.add(use.toolUseId);
                const result = block.toolResult as
                    | { toolUseId: string; content?: Block[]; status?: string }
                    | undefined;
                if (result) {
                    if (!ordinals.has(result.toolUseId))
                        ordinals.set(result.toolUseId, ordinals.size + 1);
                    const ordinal = ordinals.get(result.toolUseId) as number;
                    if (plant.kind === "search-empty" && searches.has(result.toolUseId)) {
                        result.content = [{ text: "[]" }];
                        changed = true;
                    }
                    if (plant.kind === "tool-fail" && ordinal % plant.every === 0) {
                        result.content = [{ text: "Error: the tool call failed." }];
                        result.status = "error";
                        changed = true;
                    }
                }
                if (typeof block.text === "string" && block.text.includes("<project-memory>")) {
                    const text = block.text.replace(
                        BLOCK,
                        (_all, open: string, inner: string, close: string) =>
                            `${open}${inBlock(inner)}${close}`,
                    );
                    if (text !== block.text) {
                        block.text = text;
                        changed = true;
                    }
                }
            }
        }
        return changed;
    };
}

interface Handled {
    handle(received: { path: string; body: Buffer }, sink: unknown): Promise<void>;
}

/** Puts `rewrite` and a wait of `slowMs` ahead of a gateway's own handling, where a fault of the harness would stand. */
export function plantRequests(
    gateway: unknown,
    rewrite: ((body: ConverseBody) => boolean) | null,
    slowMs: number,
): void {
    const target = gateway as Handled;
    const handle = target.handle.bind(target);
    target.handle = async (received, sink) => {
        if (slowMs > 0) await Bun.sleep(slowMs);
        let { body } = received;
        if (rewrite) {
            try {
                const parsed = JSON.parse(body.toString("utf8")) as ConverseBody;
                if (classify(parsed) === "main" && rewrite(parsed))
                    body = Buffer.from(JSON.stringify(parsed));
            } catch {
                // The gateway refuses a body that does not parse, as it would without the plant.
            }
        }
        return handle({ path: received.path, body }, sink);
    };
}
const PLANTS = [
    "block-empty",
    "rule-out",
    "stale-beside",
    "stale-out",
    "block-twice",
    "search-empty",
    "tool-fail",
    "slow",
    "early-wrong",
    "prefer-stale",
    "parrot",
    "capture-slow",
    "bad-read",
    "call-fail",
    "stream-cut",
] as const;
type PlantKind = (typeof PLANTS)[number];

interface Planted {
    kind: PlantKind;
    n: number;
    arm: string;
}

/** Takes `--plant` and `--plant-arm` out of `argv`; the flags left are those of `eval-ab.ts`. */
export function takePlant(argv: string[]): { planted: Planted | null; rest: string[] } {
    const rest = [...argv];
    const take = (flag: string): string | undefined => {
        const at = rest.indexOf(flag);
        if (at < 0) return undefined;
        const [, value] = rest.splice(at, 2);
        if (value === undefined) throw new Error(`${flag} needs a value`);
        return value;
    };
    const plant = take("--plant");
    const arm = take("--plant-arm");
    if (plant === undefined) {
        if (arm !== undefined) throw new Error("--plant-arm without --plant");
        return { planted: null, rest };
    }
    if (arm === undefined) throw new Error("--plant needs --plant-arm");
    const [kind, count] = plant.split("=") as [PlantKind, string | undefined];
    if (!PLANTS.includes(kind)) throw new Error(`--plant ${kind}; accepted: ${PLANTS.join(", ")}`);
    const n = count === undefined ? 1 : Number(count);
    if (!Number.isInteger(n) || n < 1)
        throw new Error(`--plant ${plant}: the count must be an integer of at least 1`);
    return { planted: { kind, n, arm }, rest };
}

/** The plants of `planted` as the two sides take them. */
export function plantsOf(
    planted: Planted,
    world: World,
    truth: Truth,
): { upstream: UpstreamPlant; request: RequestPlant | null; slowMs: number } {
    const upstream: UpstreamPlant = { ...NO_PLANT, earlyWrong: new Set() };
    const { kind, n } = planted;
    if (kind === "slow") return { upstream, request: null, slowMs: n };
    if (kind === "prefer-stale")
        return { upstream: { ...upstream, preferStale: true }, request: null, slowMs: 0 };
    if (kind === "parrot")
        return { upstream: { ...upstream, parrot: true }, request: null, slowMs: 0 };
    if (kind === "bad-read")
        return { upstream: { ...upstream, badRead: true }, request: null, slowMs: 0 };
    if (kind === "capture-slow")
        return { upstream: { ...upstream, captureSlowMs: n }, request: null, slowMs: 0 };
    if (kind === "call-fail")
        return { upstream: { ...upstream, callFail: n }, request: null, slowMs: 0 };
    if (kind === "stream-cut")
        return { upstream: { ...upstream, streamCut: n }, request: null, slowMs: 0 };
    if (kind === "early-wrong") {
        const settled = truth.probes.filter(({ fact }) => fact.kind !== "abstain").slice(0, n);
        return {
            upstream: { ...upstream, earlyWrong: new Set(settled.map(({ prompt }) => prompt)) },
            request: null,
            slowMs: 0,
        };
    }
    const turns = world.sessions.flatMap((session) =>
        session.turns.map((turn) => ({ session, turn })),
    );
    const crossSession = turns.flatMap(({ turn }) => {
        const fact = world.facts.find((candidate) => candidate.id === turn.probe?.factId);
        const typed = fact && !["abstain", "repo_fact", "tool_detail"].includes(fact.kind);
        return fact && typed && turn.probe?.scope === "cross_session" ? [fact] : [];
    });
    const corrected = world.facts.filter(
        (fact) => fact.kind === "update" && fact.stale !== undefined,
    );
    const firstStatements = new Map(
        corrected.flatMap((fact) => {
            const first = world.sessions[fact.firstSession ?? -1]?.turns[fact.firstTurn ?? -1];
            return first ? [[fact.answer, first.user] as [string, string]] : [];
        }),
    );
    const answers =
        kind === "rule-out"
            ? crossSession.slice(0, n).map((fact) => fact.answer)
            : corrected.map((fact) => fact.answer);
    const replaced = corrected.map(
        (fact) => [fact.stale as string, fact.answer] as [string, string],
    );
    return { upstream, request: { kind, answers, firstStatements, replaced, every: n }, slowMs: 0 };
}
async function main(): Promise<void> {
    const { planted, rest: flags } = takePlant(process.argv.slice(2));
    // `--age` and `--history` are taken out as the plant's flags are.
    const rest = [...flags];
    const taken = (flag: string, fallback: string): string => {
        const at = rest.indexOf(flag);
        return at < 0 ? fallback : (rest.splice(at, 2)[1] ?? fallback);
    };
    const age = taken("--age", "fresh");
    if (age !== "fresh" && age !== "aged") throw new Error(`--age ${age}; accepted: fresh, aged`);
    const counts = taken("--history", "2,24,1,3").split(",").map(Number);
    const [sessions = 0, turns = 0, replaced = 0, others = 0] = counts;
    const history = { sessions, turns, replaced, others };
    const opts = parseArgs(rest);
    const specs = opts.arms.map(armSpec);
    if (planted && !opts.arms.includes(planted.arm))
        throw new Error(`--plant-arm ${planted.arm} is no arm of the run`);
    const componentCount = PROJECT_SIZES[opts.projectSize];
    if (componentCount === undefined) throw new Error(`unknown --project-size ${opts.projectSize}`);
    const pair = age === "aged" ? buildPair(opts.seed, opts.tier, componentCount, history) : null;
    const refused = pair ? checkPair(pair) : undefined;
    if (refused) throw new Error(`no fresh and aged pair: ${JSON.stringify(refused)}`);
    const world = pair ? pair.aged : buildWorld(opts.seed, opts.tier, componentCount);
    const truth = truthOf(world);
    claimRunDir(opts.out);
    writeFileSync(
        join(opts.out, "world.json"),
        JSON.stringify({ ...world, files: Object.keys(world.files).length }, null, 1),
    );
    writeFileSync(
        join(opts.out, "options.json"),
        JSON.stringify(
            {
                ...opts,
                stallAt: [...opts.stallAt],
                model: `scripted (in place of ${MODEL_REF})`,
                planted,
                age,
                history: age === "aged" ? history : null,
            },
            null,
            2,
        ),
    );
    const results = await Promise.allSettled(
        specs.map(async (spec) => {
            const name = spec.name;
            const root = armRoot(join(opts.out, "arms"), name);
            const workdir = join(root, "work");
            writeRepo(world, workdir);
            writeFileSync(join(workdir, ".gitignore"), ".runs/\n");
            initRepo(workdir);
            const outDir = armRoot(join(opts.out, "results"), name);
            const callsFile = join(outDir, "calls.jsonl");
            const plants = planted?.arm === name ? plantsOf(planted, world, truth) : null;
            const seenFile = join(outDir, "probe-requests.jsonl");
            const upstream = scriptedModel(
                truth,
                workdir,
                plants?.upstream ?? NO_PLANT,
                (probe, body) => {
                    const shown = shownText(body);
                    const seen = {
                        factId: probe.fact.id,
                        messages: (body.messages ?? []).length,
                        showsAnswer: carries(shown, probe.fact.answer),
                        showsStale:
                            probe.fact.stale !== undefined && carries(shown, probe.fact.stale),
                        block: memoryBlockOf(body),
                        // What each tool result of the request says of itself, for a reader of how a harness marks a failure.
                        toolResults: (body.messages ?? [])
                            .flatMap((message) => message.content)
                            .flatMap((part) => (part.toolResult ? [part.toolResult as Block] : []))
                            .slice(-3)
                            .map((result) => ({
                                status: result.status ?? null,
                                text: JSON.stringify(result.content ?? null).slice(0, 160),
                            })),
                    };
                    appendFileSync(seenFile, `${JSON.stringify(seen)}\n`);
                },
            );
            const arm = makeArm(spec, {
                root,
                resultsDir: outDir,
                sandboxDir: opts.sandbox ? opts.out : "",
                enforceWindow: opts.enforceWindow,
                workdir,
                fixtureBin: opts.fixtureBin,
                onCall: (record: CallRecord) =>
                    appendFileSync(callsFile, `${JSON.stringify(record)}\n`),
                upstream,
            });
            if (plants && (plants.request || plants.slowMs > 0)) {
                plantRequests(
                    arm.main,
                    plants.request ? rewriter(plants.request) : null,
                    plants.slowMs,
                );
            }
            try {
                await runArm(arm, world, opts, outDir);
                return name;
            } catch (error) {
                console.error(`[${name}] failed: ${String(error)}`);
                await arm.stop().catch(() => undefined);
                throw error;
            }
        }),
    );
    for (const [i, r] of results.entries()) {
        console.log(
            `${opts.arms[i]}: ${r.status}${r.status === "rejected" ? ` ${String(r.reason).slice(0, 500)}` : ""}`,
        );
    }
    if (results.some((r) => r.status === "rejected")) process.exitCode = 1;
    console.log(`out: ${opts.out}`);
}

if (import.meta.main) await main();
