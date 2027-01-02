/**
 * The bench of the outside seat h672 (explore, fields): made-up runs of the comparison of memory means, lived by the
 * tree's own driver (`compare`) through the tree's invented harness and scored by the tree's own `eval_runner`. Every
 * project, value, label and bound here is invented by the seat. No model is asked and no call leaves the loopback.
 */
import { spawnSync } from "node:child_process";
import {
    chmodSync,
    cpSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { type ArmReport, type Comparison, compare, type GivenInputs, type Means } from "../src/ab-eval/compare";
import {
    type ConverseBody,
    classify,
    estimateTokens,
    requestText,
    turnExchanges,
    turnStart,
    type Upstream,
} from "../src/ab-eval/gateway";
import { type HarnessFile, parseHarness } from "../src/ab-eval/harness-file";
import { INVENTED_PROGRAM, inventedFile, inventedInputs } from "../src/ab-eval/invented-harness";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { type AnswerEvents, textEvents, toolUseEvents } from "../src/bedrock-peer/eventstream";

export const REPO = join(import.meta.dir, "../../..");
export const RUNNER = join(REPO, "target/debug/examples/eval_runner");
/** Where the small records of each case are kept: `H672_KEPT`, or the seat's own place. */
export const KEPT = process.env.H672_KEPT ?? join(process.env.HOME ?? "", "research/outside");
/**
 * The room in which each run lives and which it leaves again: `H672_ROOM`, or a directory of its own under the
 * temporary directory. Its path stands in each arm's requests, so two rooms of unequal length give token sums that
 * differ by a few.
 */
export function room(): string {
    made ??= process.env.H672_ROOM ?? mkdtempSync(join(process.env.TMPDIR ?? tmpdir(), "h672-"));
    return made;
}
let made: string | undefined;
/** The search of the keyed server as the invented harness names it. */
export const SEARCH = "mcp__keyed__search";

export interface Asked {
    prompt: string;
    /** The words of the task's subject. */
    query: string;
}

type Messages = NonNullable<ConverseBody["messages"]>;

const textsOf = (message?: Messages[number]) =>
    (message?.content ?? []).flatMap(({ text }) => (typeof text === "string" ? [text] : []));

/** The task that the user typed last, as `scripted-model.ts` finds it. */
function taskOf<T extends Asked>(body: ConverseBody, tasks: readonly T[]): T | undefined {
    const messages = body.messages ?? [];
    const asks = (message: Messages[number]) =>
        message.role === "user" && textsOf(message).some((text) => tasks.some(({ prompt }) => text.includes(prompt)));
    const at = Math.max(turnStart(messages), messages.map(asks).lastIndexOf(true));
    const typed = textsOf(messages[at]).join("\n");
    const end = ({ prompt }: Asked) => typed.lastIndexOf(prompt) + prompt.length;
    return tasks.filter(({ prompt }) => typed.includes(prompt)).sort((a, b) => end(b) - end(a))[0];
}

/** Whether the request offers the keyed search and its last turn holds no call of it yet. */
function owesSearch(body: ConverseBody): boolean {
    const offered = (body.toolConfig?.tools ?? []).map((tool) => tool.toolSpec?.name);
    const messages = body.messages ?? [];
    const used = turnExchanges(messages, turnStart(messages)).map(({ name }) => name);
    return offered.includes(SEARCH) && !used.includes(SEARCH);
}

async function* streamed(events: AnswerEvents, requestBytes: number, delayMs = 0) {
    if (delayMs > 0) await Bun.sleep(delayMs);
    for (const [type, member] of events) yield { [type]: member };
    const inputTokens = estimateTokens(requestBytes);
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    yield { metadata: { usage, metrics: { latencyMs: 1 } } };
}

/** An upstream that answers each request of an agent's task with what `decide` gives for it. */
export function reader<T extends Asked>(
    tasks: readonly T[],
    decide: (body: ConverseBody, task: T) => AnswerEvents,
    other: string,
    delayMs: (body: ConverseBody) => number = () => 0,
): Upstream {
    return async (command) => {
        if (!(command instanceof ConverseStreamCommand)) throw new Error("events alone");
        const body = { ...command.input } as ConverseBody;
        const bytes = Buffer.byteLength(JSON.stringify(command.input));
        const task = classify(body) === "main" ? taskOf(body, tasks) : undefined;
        const events = task ? decide(body, task) : textEvents(other);
        return { stream: streamed(events, bytes, delayMs(body)) };
    };
}

/** `forTask` for a request of an agent that asks one of `tasks`, and `other` for every other request. */
export function tasksElse(tasks: readonly Asked[], forTask: Upstream, other: Upstream): Upstream {
    return (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const isTask = classify(body) === "main" && taskOf(body, tasks) !== undefined;
        return isTask ? forTask(command, sent) : other(command, sent);
    };
}

const searched = (body: ConverseBody, { query }: Asked) =>
    toolUseEvents(`tooluse_scripted${(body.messages ?? []).length}`, SEARCH, { query });

/**
 * The tree's own scripted reader (`scriptedModel`: "the value that is right where the request carries it, else a
 * replaced one that it carries, else the abstention"), which is handed the labels. Ahead of its answer it searches once
 * where the invented harness offers the keyed search, as that reader does for Pi and OpenCode.
 */
export function labelReader(truth: ScriptedTruth): Upstream {
    const answering = scriptedModel(truth);
    const searching = reader(truth.tasks, searched, "Noted.");
    return (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const isTask = classify(body) === "main" && taskOf(body, truth.tasks) !== undefined;
        return isTask && owesSearch(body) ? searching(command, sent) : answering(command, sent);
    };
}

const wholeWord = (word: string) =>
    new RegExp(`(?<![A-Za-z0-9_])${word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(?![A-Za-z0-9_])`, "i");

/**
 * A reader that is handed no label. It searches once where the search is offered. It then answers the value of the
 * first sentence outside the tasks' own prompts that holds every word of the subject and states a value behind "is",
 * and else abstains or, as a guesser, names the first value that the prompt lists.
 */
export function blindReader(tasks: readonly Asked[], abstain: string, guess = false): Upstream {
    return reader(
        tasks,
        (body, task) => {
            if (owesSearch(body)) return searched(body, task);
            let shown = requestText(body);
            for (const { prompt } of tasks) shown = shown.split(prompt).join(" ");
            const words = task.query.split(/\s+/).map(wholeWord);
            for (const sentence of shown.split(/(?<=[.!?])\s+|\n/)) {
                const stated = words.every((word) => word.test(sentence)) && /\bis ([A-Za-z0-9-]+)/.exec(sentence);
                if (stated) return textEvents(stated[1] as string);
            }
            const listed = guess ? /:\s*([A-Za-z0-9-]+)(?:,| or )/.exec(task.prompt)?.[1] : undefined;
            return textEvents(listed ?? abstain);
        },
        "Noted.",
    );
}

export interface Case {
    name: string;
    workflow: Workflow;
    labels: Labels;
    thresholds?: unknown;
    means: Means[];
    upstream: Upstream;
    inputs?: GivenInputs;
    /** Another harness than the invented one, with the daemon's fixture that its arms start. */
    harness?: HarnessFile;
    fixtureBin?: string;
    /** Keeps the run's whole directory in the room where it is true; the small records are kept in any case. */
    keepRun?: boolean;
}

export interface Lived {
    kept: string;
    reports: ArmReport[];
    scores: any;
    wallMs: number;
}

function program(): string {
    const path = join(room(), "bin/invented-harness");
    if (!existsSync(path)) {
        mkdirSync(join(room(), "bin"), { recursive: true });
        writeFileSync(path, INVENTED_PROGRAM);
        chmodSync(path, 0o755);
    }
    return path;
}

function step(words: string[]): void {
    const done = spawnSync(RUNNER, words, { encoding: "utf8" });
    if (done.status !== 0) throw new Error(`eval_runner ${words[0]} ended with ${done.status}: ${done.stderr}`);
}

/** Lives `given` once with the tree's driver, scores and reports it with the tree's `eval_runner`, and keeps the records. */
export async function lived(given: Case): Promise<Lived> {
    const { name, workflow, labels, thresholds, means, upstream } = given;
    const dir = join(room(), "runs", name);
    const kept = join(KEPT, name);
    if (existsSync(dir) || existsSync(kept)) throw new Error(`${name} was lived before`);
    mkdirSync(join(room(), "runs"), { recursive: true });
    mkdirSync(kept, { recursive: true });
    const harness = given.harness ?? parseHarness(JSON.stringify(inventedFile(program())));
    // Each call that reaches the model's place, by its time behind the run's start, its caller and what its tools say of the means.
    const timeline: object[] = [];
    const began = performance.now();
    const watched: Upstream = (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const tools = (body.toolConfig?.tools ?? []).map((tool) => tool.toolSpec?.name ?? "");
        let offers = tools.length > 0 ? "none" : "";
        if (tools.some((tool) => /keyed.*search/.test(tool))) offers = "keyed";
        if (tools.includes("eidnara_search")) offers = tools.includes("eidnara_memory") ? "eidnara" : "eidnara_off";
        const bytes = Buffer.byteLength(JSON.stringify(command.input));
        timeline.push({ t_ms: Math.round(performance.now() - began), caller: classify(body), offers, bytes });
        return upstream(command, sent);
    };
    const comparison: Comparison = {
        workflow,
        harnesses: [harness],
        means,
        inputs: given.inputs ?? inventedInputs(120_000),
        upstream: watched,
        fixtureBin: given.fixtureBin ?? program(),
        dir,
    };
    const from = performance.now();
    const reports = await compare(comparison);
    const wallMs = Math.round(performance.now() - from);
    // A record is written once its arm has stopped, so the times of the files are the ends of the arms in their order.
    const ended = (file: string) => statSync(join(dir, "records", file)).mtimeMs;
    const arms = readdirSync(join(dir, "records"))
        .filter((file) => file.endsWith(".jsonl"))
        .map((file) => ({ arm: file.replace(".jsonl", ""), ended_ms: Math.round(ended(file) - ended("manifest.json")) }))
        .sort((a, b) => a.ended_ms - b.ended_ms)
        .map((arm, i, all) => ({ place: i + 1, ...arm, lasted_ms: arm.ended_ms - (all[i - 1]?.ended_ms ?? 0) }));
    writeFileSync(join(kept, "arm-times.json"), `${JSON.stringify(arms, null, 1)}\n`);
    writeFileSync(join(kept, "timeline.jsonl"), timeline.map((call) => `${JSON.stringify(call)}\n`).join(""));
    const files = { labels: join(kept, "labels.json"), thresholds: join(kept, "thresholds.json") };
    writeFileSync(join(kept, "workflow.json"), `${JSON.stringify(workflow, null, 2)}\n`);
    writeFileSync(files.labels, `${JSON.stringify(labels, null, 2)}\n`);
    if (thresholds) writeFileSync(files.thresholds, `${JSON.stringify(thresholds, null, 2)}\n`);
    const bounds = thresholds ? ["--thresholds", files.thresholds] : [];
    const scores = join(dir, "scores.json");
    step(["compare-score", "--run", join(dir, "records"), "--labels", files.labels, ...bounds, "--out", scores]);
    step(["compare-report", "--run", dir, "--scores", scores, "--out", join(dir, "report")]);
    for (const part of ["records", "report", "scores.json", "work.json"]) {
        cpSync(join(dir, part), join(kept, part), { recursive: true });
    }
    if (!given.keepRun && dir.startsWith(`${room()}/runs/`)) {
        console.error(`deleting ${dir}`);
        rmSync(dir, { recursive: true });
    }
    return { kept, reports, scores: JSON.parse(readFileSync(join(kept, "scores.json"), "utf8")), wallMs };
}

/** A turn of history in which the user states `text` and the agent notes it. */
export const said = (text: string) => ({ user: text, steps: [{ text: "Noted." }] });
