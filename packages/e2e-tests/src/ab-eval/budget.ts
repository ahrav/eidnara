/**
 * What one task of a comparison may spend, in one count behind both gateways of an arm while the task's row is open: each
 * call that is made of the model, the harness's own and the product's alike, and each tool call that an answer asks for. A
 * call that the provider refused for now and that the gateway sends once more is one call.
 * A call that would pass a limit ends the task, as one does of which the usage shows that it passed it, or whose answer was
 * cut at what was left. The harness's calls are refused from there on, but for a compaction (`comesAgain`).
 */
import { canonicalJson } from "../canonical-json";
import type { GivenInputs, ModelCall } from "./compare";

type Limits = Omit<GivenInputs["budget"], "context_window_tokens">;
type Owner = ModelCall["owner"];

export class TaskBudget {
    /** The limit that ended the task, whose call passed it or would have, and when by the clock of `performance`. */
    spent?: { limit: keyof Limits; by: Owner; at: number };
    private readonly used = { calls: 0, tools: 0, tokensIn: 0, tokensOut: 0 };
    /** How many answers in a row asked for nothing but tool calls that the task had made. */
    private idle = 0;
    private readonly made = new Set<string>();

    constructor(private readonly limits: Limits) {}

    private end(limit: keyof Limits, by: Owner): false {
        this.spent ??= { limit, by, at: performance.now() };
        return false;
    }

    /** Whether one more call fits, and counts it: its input by what is `estimated`, as a rule above the provider's count. */
    takes(estimated: number, owner: Owner): boolean {
        const { limits, used } = this;
        if (this.spent) return false;
        if (used.calls + 1 > limits.max_model_calls) return this.end("max_model_calls", owner);
        if (used.tokensIn + estimated > limits.max_tokens_in)
            return this.end("max_tokens_in", owner);
        if (this.outputLeft < 1) return this.end("max_tokens_out", owner);
        if (owner === "harness" && this.idle >= limits.max_no_progress_iterations)
            return this.end("max_no_progress_iterations", owner);
        used.calls += 1;
        used.tokensIn += estimated;
        return true;
    }

    /** What a call may still write. Calls side by side are each given all of it, and the count behind them tells. */
    get outputLeft(): number {
        return this.limits.max_tokens_out - this.used.tokensOut;
    }

    /**
     * Puts what a call took, by the provider's names, in the place of its estimate, which stands where no usage came. Of
     * what it wrote there is an estimate then too, from what `arrived`: the provider can have written more.
     */
    took(
        { estimated, arrived }: { estimated: number; arrived: number },
        usage: Record<string, unknown>,
        isCut: boolean,
        by: Owner,
    ) {
        const count = (name: string, other = 0) => {
            const given = usage[name];
            return Number.isSafeInteger(given) && Number(given) >= 0 ? Number(given) : other;
        };
        const cached = count("cacheReadInputTokens") + count("cacheWriteInputTokens");
        this.used.tokensIn += count("inputTokens", estimated) + cached - estimated;
        this.used.tokensOut += count("outputTokens", arrived);
        if (this.used.tokensIn > this.limits.max_tokens_in) this.end("max_tokens_in", by);
        if (isCut || this.outputLeft < 0) this.end("max_tokens_out", by);
    }

    /** Whether one more tool call fits, and counts it. */
    takesTool(owner: Owner): boolean {
        this.used.tools += 1;
        const isOver = this.used.tools > this.limits.max_tool_calls;
        return this.spent || isOver ? this.end("max_tool_calls", owner) : true;
    }

    /** Takes the tool calls of one answer to the harness. */
    answered(asked: readonly { name: string; input: unknown }[]): void {
        const keys = asked.map(({ name, input }) => canonicalJson([name, input]));
        const isIdle = keys.length > 0 && keys.every((key) => this.made.has(key));
        this.idle = isIdle ? this.idle + 1 : 0;
        for (const key of keys) this.made.add(key);
    }
}
