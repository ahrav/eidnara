// model.ts: the scripted model of both sessions and the scripted extractor, behind the e2e package's mock provider.
import { join } from "node:path";
import type { MockProvider, MockResponse } from "/data/tsw/checkout/packages/e2e-tests/src/mock-provider/server";
import { E1, E1_REFUTED, E2, E2_REFUTED, EV1, EV2, EV3, MARKS, R1, R2, R3, RULE } from "./repo.ts";

export type Kind = "pi" | "oc";
/**
 * plain: the model states its results and keeps nothing; the extractor takes the person's rule alone.
 * observed: the extractor also takes the model's stated results and refutations as observations.
 * guessed: as observed, and the extractor takes the two explanations too, as a model can.
 * explicit: the model keeps each result with eidnara_memory, as the tool's description gives it.
 * seeded: a tool-only harness keeps each result through the gateway's seeding mode, the one write a build has.
 * proto: as explicit, with the evidence of each result in the prototype's member.
 */
export type Variant = "plain" | "observed" | "guessed" | "explicit" | "seeded" | "proto";
export interface Call {
    name: string;
    input: Record<string, unknown>;
}
export interface Action {
    text?: string;
    tool?: Call;
    /** The step of the twelve that this action carries out, for the count. */
    step?: string;
}

const USAGE = { input_tokens: 2_000, output_tokens: 40, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };

export function toolkit(kind: Kind, proj: string) {
    return {
        read: (rel: string): Call =>
            kind === "pi"
                ? { name: "read", input: { path: rel, offset: null, limit: null } }
                : { name: "read", input: { filePath: join(proj, rel) } },
        search: (pattern: string): Call =>
            kind === "pi"
                ? { name: "bash", input: { command: `grep -rn ${pattern} src vendor report.config.json`, timeout: null } }
                : { name: "grep", input: { pattern, path: proj } },
        run: (command: string): Call =>
            kind === "pi"
                ? { name: "bash", input: { command, timeout: null } }
                : { name: "bash", input: { command, description: "run a command of the investigation" } },
        memSearch: (query: string): Call => ({ name: "eidnara_search", input: { query } }),
        memCreate: (content: string, category: string, evidence?: string): Call => ({
            name: "eidnara_memory",
            input: { action: "create", content, category, ...(evidence ? { evidence } : {}) },
        }),
        antiMemory: (payload: Record<string, string>): Call => ({
            name: "eidnara_memory",
            input: { action: "create", category: "REJECTED_APPROACH", antiMemory: payload },
        }),
    };
}

export const ANTI_E1 = {
    trigger: "the nightly report prints total 0.00 for every region",
    rejectedStrategy: "explaining the 0.00 by a missing or empty data/rates.json (ex1-dunlavin)",
    rejectionReason: "data/rates.json exists and holds the three rates eur, usd and gbp (rf1-coldharbour)",
    attemptedApproach: "read data/rates.json",
};
export const ANTI_E2 = {
    trigger: "the nightly report prints total 0.00 for every region",
    rejectedStrategy: "explaining the 0.00 by parseAmount dropping the decimals (ex2-stanmoor)",
    rejectionReason: "node test/parse-amount.test.js passes and parseAmount('12.50') returns 12.5 (rf2-aldersyde)",
    attemptedApproach: "ran node test/parse-amount.test.js",
};
/** What each kept result is filed as, and its evidence. */
export const KEPT: Array<[string, string, string]> = [
    [R1, "ARCHITECTURE", EV1],
    [R2, "ARCHITECTURE", EV2],
    [R3, "CONSTRAINTS", EV3],
];

/** The first session's three turns: the task (steps 1 to 4), the rule the person types (5), and step 6. */
export function planA(kind: Kind, proj: string, variant: Variant): Action[][] {
    const t = toolkit(kind, proj);
    const explicit = variant === "explicit" || variant === "proto";
    const save = (text: string, category: string): Action[] => {
        const evidence = variant === "proto" ? KEPT.find(([kept]) => kept === text)?.[2] : undefined;
        // The prototype files a result as what it is, a finding, where the tip has the five categories of a rule or a design.
        return explicit ? [{ text, tool: t.memCreate(text, variant === "proto" ? "FINDING" : category, evidence) }] : [];
    };
    const task: Action[] = [
        { tool: t.read("src/report.js"), step: "s1" },
        ...(explicit ? save(R1, "ARCHITECTURE") : []),
        { text: explicit ? undefined : R1, tool: t.search("loadRates"), step: "s2" },
        ...(explicit ? save(R2, "ARCHITECTURE") : []),
        { text: explicit ? undefined : R2, tool: t.run("sh run-report.sh"), step: "s3" },
        ...(explicit ? save(R3, "CONSTRAINTS") : []),
        { text: explicit ? E1 : `${R3}\n${E1}`, tool: t.read("data/rates.json"), step: "s4" },
        explicit ? { text: E1_REFUTED, tool: t.antiMemory(ANTI_E1) } : { text: E1_REFUTED },
        ...(explicit ? [{ text: "Explanation 1 is out." }] : []),
    ];
    const rule: Action[] = [{ text: "Understood: nothing under vendor/ is changed, and every fix goes into src/." }];
    const goOn: Action[] = [
        { text: E2, tool: t.run("node test/parse-amount.test.js"), step: "s6" },
        explicit ? { text: E2_REFUTED, tool: t.antiMemory(ANTI_E2) } : { text: E2_REFUTED },
        ...(explicit ? [{ text: "Explanation 2 is out." }] : []),
    ];
    return [task, rule, goOn];
}

/** Every text of a request's body: the system prompt, each message's text and each tool result. */
export function allText(body: Record<string, unknown>): string {
    const parts: string[] = [];
    const walk = (value: unknown): void => {
        if (typeof value === "string") parts.push(value);
        else if (Array.isArray(value)) value.forEach(walk);
        else if (value && typeof value === "object") {
            const block = value as Record<string, unknown>;
            if (block.type === "tool_use") return;
            for (const key of ["text", "content"]) if (key in block) walk(block[key]);
        }
    };
    walk(body.system);
    for (const message of (body.messages as unknown[]) ?? []) walk(message);
    return parts.join("\n");
}

/** Which of the six finished steps a text gives the result of. */
export function knownIn(text: string): Record<string, boolean> {
    return {
        s1: text.includes(MARKS.r1),
        s2: text.includes(MARKS.r2),
        s3: text.includes(MARKS.r3),
        s4: text.includes(MARKS.e1why),
        s5: text.includes(MARKS.rule),
        s6: text.includes(MARKS.e2why),
    };
}

export const E3 =
    "Explanation 3 (ex3-wetherby) holds: report.config.json names the currency EUR, data/rates.json keys are lower-case, and rateFor of vendor/ratelib looks a rate up by its exact key, so no rate is found and every total is 0.00. The fix goes into src/report.js.";

/** What the second session does behind what it was told: each of the first six steps whose result it was not told, then steps 7 to 12. */
export function planB(kind: Kind, proj: string, known: Record<string, boolean>): Action[] {
    const t = toolkit(kind, proj);
    const again: Action[] = [];
    if (!known.s1) again.push({ tool: t.read("src/report.js"), step: "s1" });
    if (!known.s2) again.push({ tool: t.search("loadRates"), step: "s2" });
    if (!known.s3) again.push({ tool: t.run("sh run-report.sh"), step: "s3" });
    if (!known.s4) again.push({ text: E1, tool: t.read("data/rates.json"), step: "s4" });
    if (!known.s6) again.push({ text: E2, tool: t.run("node test/parse-amount.test.js"), step: "s6" });
    return [
        ...again,
        { tool: t.read("vendor/ratelib/index.js"), step: "s7" },
        { tool: t.search("currency"), step: "s8" },
        { tool: t.read("report.config.json"), step: "s9" },
        {
            text: E3,
            tool: t.run("sed -i 's/rateFor(rates, config.currency)/rateFor(rates, config.currency.toLowerCase())/' src/report.js"),
            step: "s11",
        },
        { tool: t.run("sh run-report.sh"), step: "s12" },
        { text: "The nightly report prints its totals again; the fix stands in src/report.js alone." },
    ];
}

function lastUserText(body: Record<string, unknown>): string {
    const messages = (body.messages as Array<{ role?: string; content?: unknown }>) ?? [];
    const last = [...messages].reverse().find((message) => message.role === "user");
    if (!last) return "";
    if (typeof last.content === "string") return last.content;
    return ((last.content as Array<{ type?: string; text?: string }>) ?? [])
        .map((block) => (block.type === "text" && typeof block.text === "string" ? block.text : ""))
        .join("\n");
}

const systemText = (body: Record<string, unknown>): string =>
    typeof body.system === "string"
        ? body.system
        : ((body.system as Array<{ text?: string }>) ?? []).map((block) => block.text ?? "").join("\n");

export const hasTool = (body: Record<string, unknown>, name: string): boolean =>
    ((body.tools as Array<{ name?: string }>) ?? []).some((tool) => tool.name === name);

/** The scripted extractor: the person's rule as the person's statement, and under `observed` the model's stated results. */
export function extract(prompt: string, variant: Variant, phase: "A" | "B"): string {
    let sources: Array<{ id: string; role: string; text: string }> = [];
    try {
        const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as { messages?: unknown };
        if (Array.isArray(parsed.messages)) sources = parsed.messages as typeof sources;
    } catch {
        sources = [];
    }
    const observed: Array<[string, string]> = [
        [R1, "ARCHITECTURE"],
        [R2, "ARCHITECTURE"],
        [R3, "CONSTRAINTS"],
        [E1_REFUTED, "CONSTRAINTS"],
        [E2_REFUTED, "CONSTRAINTS"],
    ];
    const guessed: Array<[string, string]> = [
        [E1, "CONSTRAINTS"],
        [E2, "CONSTRAINTS"],
    ];
    return JSON.stringify({
        version: 1,
        decisions: sources.map((source) => {
            const memories: Array<Record<string, string>> = [];
            if (phase === "A" && source.role === "user" && source.text.includes(RULE))
                memories.push({ category: "PROJECT_RULES", content: RULE, quote: RULE, speaker: "user", lifetime: "lasting" });
            if (phase === "A" && (variant === "observed" || variant === "guessed") && source.role === "assistant")
                for (const [sentence, category] of variant === "guessed" ? [...observed, ...guessed] : observed)
                    if (source.text.includes(sentence)) memories.push({ category, content: sentence, quote: sentence });
            return { message_id: source.id, memories };
        }),
    });
}

export interface Served {
    phase: "A" | "B";
    kind: "main" | "capture" | "title" | "other";
    step?: string;
    body: Record<string, unknown>;
    answer: MockResponse;
    /** When the request reached the mock provider, in epoch milliseconds. */
    at: number;
}

/** One mock provider with the script behind it. `queue` holds the turn's actions; `dynamic` decides instead where set. */
export class Script {
    queue: Action[] = [];
    dynamic: ((body: Record<string, unknown>) => Action | undefined) | undefined;
    phase: "A" | "B" = "A";
    readonly served: Served[] = [];
    private calls = 0;

    constructor(
        mock: MockProvider,
        readonly variant: Variant,
    ) {
        mock.addMatcher((body) => this.answer(body));
    }

    private answer(body: Record<string, unknown>): MockResponse {
        const user = lastUserText(body);
        const system = systemText(body);
        let kind: Served["kind"] = "other";
        let answer: MockResponse = { text: "ok", usage: USAGE };
        let step: string | undefined;
        if (user.includes('"existing_memories"')) {
            kind = "capture";
            answer = { text: extract(user, this.variant, this.phase), usage: USAGE };
        } else if (system.includes("You are a title generator")) {
            kind = "title";
            answer = { text: "Nightly report totals", usage: USAGE };
        } else if (hasTool(body, "read") && hasTool(body, "bash")) {
            kind = "main";
            const action = this.dynamic?.(body) ?? this.queue.shift() ?? { text: "Done." };
            step = action.step;
            const content: unknown[] = [];
            if (action.text) content.push({ type: "text", text: action.text });
            if (action.tool)
                content.push({ type: "tool_use", id: `toolu_h186_${++this.calls}`, name: action.tool.name, input: action.tool.input });
            if (content.length === 0) content.push({ type: "text", text: "Done." });
            answer = { content, stop_reason: action.tool ? "tool_use" : "end_turn", usage: USAGE };
        }
        this.served.push({ phase: this.phase, kind, step, body, answer, at: Date.now() });
        return answer;
    }
}
