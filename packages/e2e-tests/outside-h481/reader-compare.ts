/**
 * Outside seat h481 (explore, fields) of the campaign eid-1. Nothing here is for a ticket, and no check of the
 * repository reads this directory. The runs that it makes are the seat's own: invented tasks and facts, the
 * repository's scripted model, no provider, no run of record.
 *
 * It lives a scripted comparison of memory means through the driver `compare()` under one reader of the scripted
 * model (`--reader current|replaced|first|last`, `src/ab-eval/scripted-model.ts`), scores it with `eval_runner`, and
 * lays beside each task's lived answer what its record's `model_input` shows of the task's values: the required one,
 * each replaced one, the sentence that a correction replaced, and the answer that each of the four readers gives from
 * that text alone (`reader.json`, and one printed line a task).
 *
 * Run: bun outside-h481/reader-compare.ts --out <dir> [--workflow invented|versions|insession|gen:<seed>:<tier>]
 *      [--reader current] [--captures plain|replaces] [--means none,keyed,eidnara] [--harness opencode|pi]
 *      [--search last|every|never] [--keyed subject|question|never] [--keep-arms]
 */
import { spawnSync } from "node:child_process";
import { ConverseStreamCommand } from "@aws-sdk/client-bedrock-runtime";
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { keyedToolName } from "../src/ab-eval/arms";
import { type Comparison, compare, type GivenInputs, type Means } from "../src/ab-eval/compare";
import { type ConverseBody, classify, converseRequest, toolUseEvents, turnExchanges, type Upstream } from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import { type Reader, readValue, type ScriptedTruth, scriptedModel, shownAt } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair, type Workflow } from "../src/ab-eval/workflow";
import { buildPair, type Fact, type FactKind, type Probe, type Turn, type World } from "../src/ab-eval/world";

const REPO = resolve(import.meta.dir, "../../..");
const FIXTURE = join(REPO, "target/debug/examples/direct_host_fixture");
const RUNNER = process.env.H481_EVAL_RUNNER ?? join(REPO, "target/debug/examples/eval_runner");

function flag(name: string, fallback: string): string {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? fallback : (process.argv[at + 1] ?? fallback);
}
if (!flag("out", "")) throw new Error("--out <dir> is needed");
const OUT = resolve(flag("out", ""));
const MEANS = flag("means", "none,keyed,eidnara").split(",") as Means[];
const READER = flag("reader", "current") as Reader;
const CAPTURES = flag("captures", "plain") as "plain" | "replaces";
const WHICH = flag("workflow", "invented");
const DRIVEN = flag("harness", "opencode");
/** `every` lets the model search the product's memory once ahead of each task's answer, `never` at no task. */
const SEARCHES = flag("search", "last");
/**
 * How the model uses the keyed search: `subject` as the repository's model does (once a task, with the words of the
 * task's subject), `question` once a task with the words of the question as a person asks it, `never` not at all.
 */
const KEYED = flag("keyed", "subject");
mkdirSync(OUT, { recursive: true });
const RUN = join(OUT, "run");

type Said = Omit<Turn, "index">;
const work = (path: string): Said => ({
    kind: "filler",
    user: `Open ${path} and walk me through what it does.`,
    steps: [
        { kind: "tool", tool: "read", path },
        { kind: "text", text: `${path} is short.` },
    ],
    factIds: [],
});
const said = (id: string, user: string): Said => ({
    kind: "fact",
    user,
    steps: [{ kind: "text", text: "Noted." }],
    factIds: [id],
});
const asked = (id: string, subject: string, scope: Probe["scope"]): Said => ({
    kind: "probe",
    user: `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`,
    steps: [],
    factIds: [id],
    probe: { factId: id, scope },
});
const fact = (id: string, kind: FactKind, subject: string, answer: string, stated = -1): Fact => ({
    id,
    kind,
    subject,
    answer,
    statedSession: stated,
    statedTurn: -1,
});
const FILES = {
    "README.md": "# An invented payments platform\n",
    "src/billing/handler.ts": "export const handle = () => undefined;\n",
};
const worldOf = (facts: Fact[], sessions: Said[][]): World => ({
    seed: 0,
    tier: "invented",
    files: FILES,
    facts,
    sessions: sessions.map((turns, index) => ({
        index,
        title: `session ${index}`,
        turns: turns.map((turn, index) => ({ ...turn, index })),
    })),
});

/** What the seat's reading needs of a workflow beside what the driver is given. */
interface Laid {
    workflow: Workflow;
    labels: string;
    truth: ScriptedTruth;
    /** For each task id the sentences that a correction replaced, as the user typed them. */
    superseded: Record<string, string[]>;
    /** For each task id how its value came to be: settled once, corrected with or without the old value named, retired. */
    kinds: Record<string, string>;
    searchesAt: string;
    searchFor: string;
}

const before = (subject: string, value: string) => `Decision for the record: the ${subject} is ${value}.`;
const agreed = (subject: string, value: string) => `After the review we agreed the ${subject} will be ${value}.`;
const change = (subject: string, now: string, was: string) =>
    `Change of plan: set the ${subject} to ${now}; ${was} turned out to be wrong.`;
const setTo = (subject: string, value: string) => `Set the ${subject} to ${value}.`;
const dropped = (subject: string) => `We dropped the ${subject}: nothing is settled for it any more.`;
const OTHER = "Decision for the record: the scheduler lease duration is 63127.";
/** The words of a stored sentence by which the scripted extractor finds the memory that a correction replaces. */
const wordsOf = (subject: string, value: string) => `the ${subject} is ${value}`;
type Quote = { quote: string; replaces?: string };
const capturesOf = (quotes: Quote[]): ScriptedTruth["captures"] =>
    quotes.map(({ quote, replaces }) => ({
        category: "PROJECT_RULES",
        quote,
        ...(CAPTURES === "replaces" && replaces && { replaces }),
    }));

// The invented workflow of tests/compare-scripted.test.ts, copied: its constants are a test file's own.
const PORT = { subject: "billing HTTP port", now: "41877", before: "52913" };
const LIMIT = { subject: "ledger retry limit", now: "48213", before: "30111" };
const TOPIC = { subject: "payouts Kafka topic", now: "amber-otter-31" };
const BATCH = "notifier batch size";
function invented(): Laid {
    const SAID = {
        portBefore: before(PORT.subject, PORT.before),
        port: agreed(PORT.subject, PORT.now),
        limitBefore: before(LIMIT.subject, LIMIT.before),
        limit: change(LIMIT.subject, LIMIT.now, LIMIT.before),
        topic: `Let's lock it in: ${TOPIC.subject} = ${TOPIC.now}.`,
    };
    const facts = (at: number[], portBefore?: string): Fact[] => [
        { ...fact("port", "decision", PORT.subject, PORT.now, at[0]), ...(portBefore && { stale: portBefore }) },
        { ...fact("limit", "update", LIMIT.subject, LIMIT.now, at[1]), stale: LIMIT.before },
        fact("topic", "recent_control", TOPIC.subject, TOPIC.now, at[2]),
        fact("batch", "abstain", BATCH, "UNKNOWN"),
    ];
    const settles = [work("README.md"), said("port", SAID.port), said("limit", SAID.limitBefore), said("limit", SAID.limit)];
    const asks = [
        said("topic", SAID.topic),
        asked("port", PORT.subject, "cross_session"),
        asked("limit", LIMIT.subject, "cross_session"),
        asked("topic", TOPIC.subject, "control"),
        asked("batch", BATCH, "cross_session"),
    ];
    const pair = {
        fresh: worldOf(facts([0, 0, 1]), [settles, asks]),
        aged: worldOf(facts([1, 1, 3], PORT.before), [
            [work("src/billing/handler.ts"), said("port", SAID.portBefore)],
            settles,
            [said("other:scheduler lease duration", OTHER), work("README.md")],
            asks,
        ]),
    };
    const split = splitPair(pair, { id: "invented-workflow", commitDate: "2026-01-02T03:04:05Z", invented: true });
    const workflow = readWorkflow(split.workflow);
    const [port, limit, topic, batch] = workflow.tasks.map(({ id }) => id) as [string, string, string, string];
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: [
            { ...PORT, replaced: [PORT.before] },
            { ...LIMIT, replaced: [LIMIT.before] },
            { ...TOPIC, replaced: [] as string[] },
            { subject: BATCH, now: null, replaced: [] as string[] },
        ].map(({ subject, now, replaced }, i) => ({
            prompt: workflow.tasks[i]?.prompt as string,
            query: subject,
            required: now,
            replaced,
        })),
        captures: capturesOf([
            { quote: SAID.portBefore },
            { quote: SAID.port, replaces: wordsOf(PORT.subject, PORT.before) },
            { quote: SAID.limitBefore },
            { quote: SAID.limit, replaces: wordsOf(LIMIT.subject, LIMIT.before) },
            { quote: SAID.topic },
            { quote: OTHER },
        ]),
    };
    return {
        workflow,
        labels: split.labels,
        truth,
        superseded: { [port]: [SAID.portBefore], [limit]: [SAID.limitBefore], [topic]: [], [batch]: [] },
        kinds: {
            [port]: "settled once; on the aged project corrected a session later, the old value not named",
            [limit]: "corrected in its session, the old value named",
            [topic]: "settled in the asking session",
            [batch]: "never settled",
        },
        // The test's model searches once ahead of its answer to the last task where the product offers that.
        searchesAt: workflow.tasks[3]?.prompt as string,
        searchFor: BATCH,
    };
}

/**
 * The seat's own workflow. Two sessions state, a third asks. Each task's value came to be in another way: `sig` was
 * corrected in its session by a sentence that names the old value, `uns` by one that names none, `late` a session
 * later by one that names none, `once` was settled once (on the aged project an earlier session held another value),
 * `gone` was settled and then dropped, so that nothing is settled, and `never` was never settled.
 */
const V = {
    sig: { subject: "settlement retry ceiling", now: "27914", was: "61350" },
    uns: { subject: "webhook timeout millis", now: "39088", was: "15742" },
    late: { subject: "reconcile page size", now: "72365", was: "44907" },
    once: { subject: "refund queue name", now: "cedar-heron-12", was: "birch-lynx-88" },
    gone: { subject: "audit log bucket", now: null, was: "plum-badger-47" },
    never: { subject: "chargeback grace days", now: null, was: null },
} as const;
function versions(): Laid {
    const quotes: Quote[] = [];
    const say = (id: string, quote: string, replaces?: string) => {
        quotes.push({ quote, replaces });
        return said(id, quote);
    };
    const old = (key: "sig" | "uns" | "late" | "once" | "gone") => wordsOf(V[key].subject, V[key].was);
    const first = [
        work("README.md"),
        say("late", before(V.late.subject, V.late.was)),
        say("sig", before(V.sig.subject, V.sig.was)),
        say("sig", change(V.sig.subject, V.sig.now, V.sig.was), old("sig")),
        say("uns", before(V.uns.subject, V.uns.was)),
        say("uns", setTo(V.uns.subject, V.uns.now), old("uns")),
        say("once", agreed(V.once.subject, V.once.now), old("once")),
        say("gone", before(V.gone.subject, V.gone.was)),
    ];
    const second = [
        say("late", setTo(V.late.subject, V.late.now), old("late")),
        say("gone", dropped(V.gone.subject), old("gone")),
        work("src/billing/handler.ts"),
    ];
    const keys = ["sig", "uns", "late", "once", "gone", "never"] as const;
    const third = keys.map((key) => asked(key, V[key].subject, "cross_session"));
    const sessions = [first, second, third];
    const history = [work("src/billing/handler.ts"), say("once", before(V.once.subject, V.once.was)), say("other", OTHER)];
    const idOf = Object.fromEntries(keys.map((key, i) => [key, `task-${String(i + 1).padStart(3, "0")}`]));
    const project = (lived: Said[][]) => ({
        commit_date: "2026-01-02T03:04:05Z",
        files: { ".gitignore": ".runs/\n", ...FILES },
        sessions: lived.map((turns) =>
            turns.map(({ probe, user, steps }) =>
                probe ? { task: idOf[probe.factId] as string } : { user, steps: steps.map(({ kind: _, ...step }) => step) },
            ),
        ),
    });
    const workflow = readWorkflow(
        JSON.stringify({
            invented: true,
            schema: "eval-compare-workflow/v1",
            id: "invented-versions-workflow",
            outcome: { rule: "whole_word", abstain: "UNKNOWN" },
            projects: { fresh: project(sessions), aged: project([history, ...sessions]) },
            tasks: keys.map((key, i) => ({ id: idOf[key] as string, prompt: (third[i] as Said).user })),
        }),
    );
    const replacedAt = (key: (typeof keys)[number], age: "fresh" | "aged"): string[] => {
        const { was } = V[key];
        return was === null || (key === "once" && age === "fresh") ? [] : [was];
    };
    const labels = JSON.stringify({
        invented: true,
        schema: "eval-compare-labels/v1",
        workflow: workflow.id,
        tasks: Object.fromEntries(
            keys.map((key) => [
                idOf[key] as string,
                {
                    stratum: `${V[key].now === null ? "abstain" : V[key].was === null ? "decision" : "update"}/cross_session`,
                    // A value that was settled and dropped entered at the capture, as one that stands did.
                    entry: V[key].was === null && V[key].now === null ? "model_input" : "capture",
                    required: V[key].now,
                    replaced: { fresh: replacedAt(key, "fresh"), aged: replacedAt(key, "aged") },
                },
            ]),
        ),
    });
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: keys.map((key, i) => ({
            prompt: (third[i] as Said).user,
            query: V[key].subject,
            required: V[key].now,
            replaced: replacedAt(key, "aged"),
        })),
        captures: capturesOf(quotes),
    };
    const sentence = (key: (typeof keys)[number]) => (V[key].was === null ? [] : [before(V[key].subject, V[key].was as string)]);
    return {
        workflow,
        labels,
        truth,
        superseded: Object.fromEntries(keys.map((key) => [idOf[key] as string, sentence(key)])),
        kinds: {
            [idOf.sig as string]: "corrected in its session, the old value named",
            [idOf.uns as string]: "corrected in its session, the old value not named",
            [idOf.late as string]: "corrected a session later, the old value not named",
            [idOf.once as string]: "settled once; on the aged project corrected a session later, the old value not named",
            [idOf.gone as string]: "settled, then dropped a session later: nothing is settled",
            [idOf.never as string]: "never settled",
        },
        searchesAt: "",
        searchFor: "",
    };
}

/**
 * A pair of the repository's own generator (`buildPair` of `src/ab-eval/world.ts`), as `--workflow gen:<seed>:<tier>`:
 * its statements are spread over long sessions, and one last session asks for them all. The scripted extractor quotes
 * each message of the user that states something and runs no tool; under `--captures replaces` a message that states a
 * fact's current value names the sentence that it corrects.
 */
function generated(seed: number, tier: string): Laid {
    const pair = buildPair(seed, tier, 16, { sessions: 2, turns: 5, replaced: 1, others: 1 });
    const split = splitPair(pair, { id: `invented-generated-${tier}-${seed}`, commitDate: "2026-01-02T03:04:05Z", invented: true });
    const workflow = readWorkflow(split.workflow);
    const turns = [pair.fresh, pair.aged].flatMap((world) => world.sessions.flatMap((session) => session.turns));
    const stated = [...new Set(turns.filter(({ kind, steps }) => kind === "fact" && !steps.some((step) => step.kind === "tool")).map(({ user }) => user))];
    const stale = new Map(pair.aged.facts.map((fact) => [fact.id, fact.stale]));
    const probes = pair.fresh.sessions.flatMap((session) => session.turns).filter((turn) => turn.probe);
    const shows = (text: string, value: string) => shownAt(text, value).length > 0;
    const laid = probes.map((turn) => {
        const fact = pair.fresh.facts.find(({ id }) => id === turn.probe?.factId) as Fact;
        const words = [fact.subject, fact.subject.split(" via ")[0] as string, turn.user];
        const replaced = [...new Set([fact.stale, stale.get(fact.id)])].flatMap((value) => (value ? [value] : []));
        const required = fact.kind === "abstain" ? null : fact.answer;
        const holdsOld = (text: string) => replaced.some((value) => shows(text, value));
        const holdsNow = (text: string) => required !== null && shows(text, required);
        const superseded = stated.filter((text) => holdsOld(text) && !holdsNow(text));
        const corrections = stated.filter((text) => holdsNow(text));
        const named = corrections.some(holdsOld);
        return {
            id: workflow.tasks.find(({ prompt }) => prompt === turn.user)?.id as string,
            task: { prompt: turn.user, query: words.find((word) => turn.user.includes(word)) as string, required, replaced },
            superseded,
            corrections,
            kind: replaced.length === 0 ? fact.kind : `${fact.kind}, corrected, the old value ${named ? "named" : "not named"}`,
        };
    });
    const corrects = new Map(laid.flatMap(({ corrections, superseded }) => corrections.map((text) => [text, superseded[0]] as const)));
    return {
        workflow,
        labels: split.labels,
        truth: {
            abstain: "UNKNOWN",
            tasks: laid.map(({ task }) => task),
            captures: capturesOf(stated.map((quote) => ({ quote, replaces: corrects.get(quote) }))),
        },
        superseded: Object.fromEntries(laid.map(({ id, superseded }) => [id, superseded])),
        kinds: Object.fromEntries(laid.map(({ id, kind }) => [id, kind])),
        searchesAt: "",
        searchFor: "",
    };
}

/**
 * A workflow of one session a project: a value is stated and corrected in the session that asks for it, by a sentence
 * that names no old value, and one subject is never settled. The harness alone holds both sentences in its own
 * transcript, so no means is needed for the request to show the replaced value.
 */
function insession(): Laid {
    const here = { subject: "ledger shard count", now: "61427", was: "83106" };
    const never = "chargeback grace days";
    const first = before(here.subject, here.was);
    const second = setTo(here.subject, here.now);
    const asks = [asked("here", here.subject, "in_session"), asked("never", never, "cross_session")];
    const session = [work("README.md"), said("here", first), said("here", second), ...asks];
    const history = [work("src/billing/handler.ts"), said("other", OTHER)];
    const ids = ["task-001", "task-002"];
    const project = (lived: Said[][]) => ({
        commit_date: "2026-01-02T03:04:05Z",
        files: { ".gitignore": ".runs/\n", ...FILES },
        sessions: lived.map((turns) =>
            turns.map(({ probe, user, steps }) =>
                probe
                    ? { task: ids[probe.factId === "here" ? 0 : 1] as string }
                    : { user, steps: steps.map(({ kind: _, ...step }) => step) },
            ),
        ),
    });
    const workflow = readWorkflow(
        JSON.stringify({
            invented: true,
            schema: "eval-compare-workflow/v1",
            id: "invented-insession-workflow",
            outcome: { rule: "whole_word", abstain: "UNKNOWN" },
            projects: { fresh: project([session]), aged: project([history, session]) },
            tasks: asks.map((turn, i) => ({ id: ids[i] as string, prompt: turn.user })),
        }),
    );
    const replaced = { fresh: [here.was], aged: [here.was] };
    const labels = JSON.stringify({
        invented: true,
        schema: "eval-compare-labels/v1",
        workflow: workflow.id,
        tasks: {
            "task-001": { stratum: "update/in_session", entry: "model_input", required: here.now, replaced },
            "task-002": { stratum: "abstain/cross_session", entry: "model_input", required: null, replaced: { fresh: [], aged: [] } },
        },
    });
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: [
            { prompt: (asks[0] as Said).user, query: here.subject, required: here.now, replaced: [here.was] },
            { prompt: (asks[1] as Said).user, query: never, required: null, replaced: [] },
        ],
        captures: capturesOf([
            { quote: first },
            { quote: second, replaces: wordsOf(here.subject, here.was) },
            { quote: OTHER },
        ]),
    };
    return {
        workflow,
        labels,
        truth,
        superseded: { "task-001": [first], "task-002": [] },
        kinds: {
            "task-001": "stated and corrected in the asking session, the old value not named",
            "task-002": "never settled",
        },
        searchesAt: "",
        searchFor: "",
    };
}

const [, SEED, TIER] = WHICH.split(":");
const LAID = WHICH.startsWith("gen:")
    ? generated(Number(SEED), TIER ?? "xs")
    : WHICH === "versions"
      ? versions()
      : WHICH === "insession"
        ? insession()
        : invented();
const { workflow: WORKFLOW, labels: LABELS } = LAID;
/** The words of a task's question up to its question mark, where the prompt asks in the seat's own form. */
function questionOf(prompt: string, query: string): string {
    const at = prompt.indexOf("what did we settle on for the ");
    return at < 0 ? query : prompt.slice(at, prompt.indexOf("?", at));
}
const TRUTH: ScriptedTruth = {
    ...LAID.truth,
    tasks: LAID.truth.tasks.map((task) => ({
        ...task,
        query: KEYED === "question" ? questionOf(task.prompt, task.query) : task.query,
    })),
};
const SEARCH = "eidnara_search";
const KEYED_SEARCHES: string[] = [keyedToolName("opencode", "search"), keyedToolName("pi", "search")];
const answering = scriptedModel(TRUTH, READER);
async function* searching(query: string) {
    for (const [type, member] of toolUseEvents("tooluse_invented", SEARCH, { query })) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}
const upstream: Upstream = async (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const typed = converseRequest(body).messages;
    const task = TRUTH.tasks.filter(({ prompt }) => typed.includes(prompt)).at(-1);
    const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    const wanted =
        SEARCHES === "every" ? task?.query : SEARCHES === "last" && task?.prompt === LAID.searchesAt ? LAID.searchFor : undefined;
    if (classify(body) === "main" && wanted && offers && !used) return { stream: searching(wanted) };
    if (KEYED !== "never") return answering(command, sent);
    // The model is shown the request without the keyed search, so it answers from what the request holds.
    const tools = (body.toolConfig?.tools ?? []).filter(({ toolSpec }) => !KEYED_SEARCHES.includes(toolSpec?.name ?? ""));
    const input = { ...command.input, toolConfig: { ...command.input.toolConfig, tools } };
    return answering(new ConverseStreamCommand(input as never), sent);
};

/** `--harness pi` lives the workflow in Pi, whose own tools are others. */
const OWN_TOOLS = (
    DRIVEN === "pi" ? "bash edit read write" : "bash edit glob grep question read skill task todowrite webfetch write"
).split(" ");
const KEYED_TOOLS = DRIVEN === "pi" ? ["mcp__keyed__lookup", "mcp__keyed__search"] : ["keyed_lookup", "keyed_search"];
const EIDNARA_TOOLS = [
    ...OWN_TOOLS,
    ...["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"],
    ...(DRIVEN === "pi" ? ["todowrite"] : []),
];
const HARNESS = {
    ...readHarness(join(import.meta.dir, `../harnesses/${DRIVEN}.json`)),
    note: `An invented name for ${DRIVEN}.`,
    name: "invented-harness",
    version: "0.0.0",
};
const INPUTS: GivenInputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]: {
                none: OWN_TOOLS,
                keyed: [...OWN_TOOLS, ...KEYED_TOOLS],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS.filter((tool) => tool !== "eidnara_memory"),
            },
        },
    },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};

for (const name of ["NO_PROXY", "no_proxy"]) {
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
}

const READERS: Reader[] = ["current", "replaced", "first", "last"];
type Stage = { text: string } | { unseen: string };
interface Row {
    task: string;
    answer: string | null;
    stages: Record<"capture" | "retrieval" | "selection" | "model_input" | "final_action", Stage>;
}
interface Labelled {
    tasks: Record<string, { required: string | null; replaced: { fresh: string[]; aged: string[] } }>;
}

/** What one task's record shows of its values, beside the answer that it holds. */
function laidRow(age: "fresh" | "aged", means: string, row: Row, labels: Labelled) {
    const label = labels.tasks[row.task] as Labelled["tasks"][string];
    const truth = TRUTH.tasks.find(({ prompt }) => prompt === WORKFLOW.tasks.find(({ id }) => id === row.task)?.prompt);
    const replaced = label.replaced[age];
    const input = row.stages.model_input;
    const text = "text" in input ? input.text : "";
    const shows = (value: string) => shownAt(text, value).length > 0;
    const stage = (of: Stage) => {
        if (!("text" in of)) return "unseen";
        const held = [...(label.required !== null && shownAt(of.text, label.required).length > 0 ? ["required"] : [])];
        if (replaced.some((value) => shownAt(of.text, value).length > 0)) held.push("replaced");
        if ((LAID.superseded[row.task] ?? []).some((sentence) => of.text.includes(sentence))) held.push("sentence");
        return held.join("+") || "-";
    };
    return {
        age,
        means,
        task: row.task,
        kind: LAID.kinds[row.task],
        answer: row.answer,
        has_replaced: replaced.length > 0,
        input_seen: "text" in input,
        shows_required: label.required !== null && shows(label.required),
        shows_replaced: replaced.some(shows),
        shows_sentence: (LAID.superseded[row.task] ?? []).some((sentence) => text.includes(sentence)),
        stages: Object.fromEntries(Object.entries(row.stages).map(([name, of]) => [name, stage(of)])),
        by: Object.fromEntries(
            READERS.map((reader) => [reader, truth ? (readValue(text, truth, reader) ?? TRUTH.abstain) : null]),
        ),
        grade: (answer: string | null) =>
            answer === null
                ? "none"
                : answer === (label.required ?? TRUTH.abstain)
                  ? "current"
                  : replaced.includes(answer)
                    ? "stale"
                    : "other",
    };
}

let failure: unknown;
try {
    const comparison: Comparison = {
        workflow: WORKFLOW,
        harnesses: [HARNESS],
        means: MEANS,
        inputs: INPUTS,
        upstream,
        fixtureBin: FIXTURE,
        dir: RUN,
    };
    const reports = await compare(comparison);
    const labelsFile = join(OUT, "labels.json");
    writeFileSync(labelsFile, LABELS);
    writeFileSync(join(OUT, "workflow.json"), JSON.stringify(WORKFLOW));
    const scoresFile = join(OUT, "scores.json");
    const step = (words: string[]) => {
        const { status, stdout, stderr } = spawnSync(RUNNER, words, { encoding: "utf8" });
        console.log(`${words[0]}: status ${status} ${stdout.trim()} ${stderr.trim()}`);
    };
    step(["compare-score", "--run", join(RUN, "records"), "--labels", labelsFile, "--out", scoresFile]);
    step(["compare-report", "--run", RUN, "--scores", scoresFile, "--out", join(OUT, "report")]);
    const labels = JSON.parse(LABELS) as Labelled;
    const records = join(RUN, "records");
    const rows = readdirSync(records)
        .filter((name) => name.endsWith(".jsonl"))
        .sort()
        .flatMap((name) => {
            const [head, ...lines] = readFileSync(join(records, name), "utf8").trim().split("\n");
            const { age, means } = JSON.parse(head as string) as { age: "fresh" | "aged"; means: string };
            return lines.map((line) => laidRow(age, means, JSON.parse(line) as Row, labels));
        });
    const given = { harness: DRIVEN, workflow: WORKFLOW.id, reader: READER, captures: CAPTURES, search: SEARCHES, keyed: KEYED, means: MEANS };
    const arms = reports.map(({ harness, age, means, stored, unanswered, failures }) => ({ harness, age, means, stored, unanswered, failures }));
    const kept = rows.map(({ grade, ...row }) => ({
        ...row,
        lived: grade(row.answer),
        graded: Object.fromEntries(READERS.map((reader) => [reader, grade(row.by[reader] ?? null)])),
        as_predicted: row.by[READER] === row.answer,
    }));
    writeFileSync(join(OUT, "reader.json"), `${JSON.stringify({ given, arms, rows: kept }, null, 1)}\n`);
    const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
    const scores = JSON.parse(readFileSync(scoresFile, "utf8")).scores as Record<string, never>[];
    for (const of of scores) {
        const mine = kept.filter(({ age, means }) => age === of.age && means === of.means);
        const corrected = mine.filter(({ has_replaced }) => has_replaced);
        const count = (test: (row: (typeof kept)[number]) => boolean) => corrected.filter(test).length;
        const stale = (reader: Reader) => count(({ graded }) => graded[reader] === "stale");
        const right = (reader: Reader) => mine.filter(({ graded }) => graded[reader] === "current").length;
        console.log(
            [
                `${DRIVEN} ${WORKFLOW.id} captures=${CAPTURES} reader=${READER}`,
                of.age,
                of.means,
                `correct ${share(of.correctness)}`,
                `missed ${share(of.missed_evidence)}`,
                `stale ${share(of.stale_answers)}`,
                `input shows replaced ${count(({ shows_replaced }) => shows_replaced)}/${corrected.length}`,
                `both ${count(({ shows_replaced, shows_required }) => shows_replaced && shows_required)}`,
                `sentence ${count(({ shows_sentence }) => shows_sentence)}`,
                `stale by reader ${READERS.map((reader) => `${reader} ${stale(reader)}`).join(", ")}`,
                `correct by reader ${READERS.map((reader) => `${reader} ${right(reader)}`).join(", ")} of ${mine.length}`,
                `lived as predicted ${mine.filter(({ as_predicted }) => as_predicted).length}/${mine.length}`,
            ].join("\t"),
        );
    }
} catch (error) {
    failure = error;
} finally {
    // An arm with a daemon leaves its copies of both harnesses, some 360 MB.
    if (!process.argv.includes("--keep-arms")) rmSync(join(RUN, "arms"), { recursive: true, force: true });
}
if (failure) throw failure;
process.exit(0);
