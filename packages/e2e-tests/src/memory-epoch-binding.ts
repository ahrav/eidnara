import { expect } from "bun:test";
import { writeFileSync } from "node:fs";
import { shellQuote } from "./ab-eval/sandbox";
import { canonicalJson } from "./canonical-json";
import type { CapturedRequest, MockProvider, RequestMatcher } from "./mock-provider/server";
import { memoryId, textOf } from "./pi-runner/rust-fixture";
import type { MemoryAdmission } from "./rust-runner/hermetic-host";
import { publishedToolName } from "./scripted-tool-call";

type Body = CapturedRequest["body"];
type Block = Record<string, unknown>;

export function signedKey(block: unknown): string | null {
    const { type, signature, data } = (block ?? {}) as Block;
    if (type === "thinking" && typeof signature === "string" && signature !== "") return signature;
    return type === "redacted_thinking" && typeof data === "string" ? data : null;
}

/** Prefix comparison treats string content and a single equivalent `text` block as identical. */
function contentOf(message: unknown): unknown[] {
    const content = (message as { content?: unknown } | null)?.content;
    if (typeof content === "string") return [{ type: "text", text: content }];
    return Array.isArray(content) ? content : [];
}

export function signedKeys(messages: readonly unknown[]): string[] {
    return messages
        .flatMap((message) => contentOf(message).map(signedKey))
        .filter((key) => key !== null);
}

function withoutCacheMarker<T>(value: T): T {
    if (!value || typeof value !== "object" || Array.isArray(value)) return value;
    const { cache_control: _marker, ...rest } = value as Block;
    return rest as T;
}

/**
 * A block's prefix also holds the blocks ahead of it in its own message, and includes only unsigned
 * content blocks. `prefixOf` removes `cache_control` from the system, tool, message and content
 * envelopes; the prefix retains `cache_control` fields inside tool schemas and tool inputs.
 */
function prefixOf(body: Body, messages: readonly unknown[], lead: readonly unknown[]): string {
    const unsigned = (content: readonly unknown[]) =>
        content.filter((block) => signedKey(block) === null).map(withoutCacheMarker);
    const bare = messages.map((message) => ({
        ...(withoutCacheMarker(message) as Block),
        content: unsigned(contentOf(message)),
    }));
    const envelopes = (value: unknown) =>
        Array.isArray(value) ? value.map(withoutCacheMarker) : value;
    return canonicalJson({
        system: envelopes(body.system),
        tools: envelopes(body.tools),
        messages: bare,
        lead: unsigned(lead),
    });
}
const INVALID = "Invalid `signature` in `thinking` block.";

/**
 * `ThinkingBinding` models the provider's signed-block validation error under the `error`
 * behavior: a signed block must match the prefix it was signed under, the signing request's system
 * prompt, tools, and messages, plus the unsigned response blocks preceding it, and must equal the
 * block that was signed, apart from its `cache_control` marker. `inConversation` selects the
 * requests of the one conversation the binding tracks.
 */
export class ThinkingBinding {
    private readonly signed = new Map<string, { prefix: string; block: string }>();
    readonly violations: string[] = [];

    constructor(private readonly inConversation: (body: Body) => boolean) {}

    /** Binds the signed blocks of `content` to `body`, the request they answer. */
    sign(body: Body, content: Block[]): Block[] {
        const messages = body.messages ?? [];
        content.forEach((block, index) => {
            const key = signedKey(block);
            if (key !== null)
                this.signed.set(key, {
                    prefix: prefixOf(body, messages, content.slice(0, index)),
                    block: canonicalJson(withoutCacheMarker(block)),
                });
        });
        return content;
    }

    check(body: Body): string | null {
        const messages = body.messages ?? [];
        for (const [index, message] of messages.entries()) {
            for (const [position, block] of contentOf(message).entries()) {
                const key = signedKey(block);
                if (key === null) continue;
                const at = `messages.${index}.content.${position}`;
                const signed = this.signed.get(key);
                if (signed?.block !== canonicalJson(withoutCacheMarker(block)))
                    return `${at}: ${INVALID}`;
                const lead = contentOf(message).slice(0, position);
                if (signed.prefix !== prefixOf(body, messages.slice(0, index), lead))
                    return `${at}: ${INVALID} The block is bound to a different conversation.`;
            }
        }
        return null;
    }

    matcher(): RequestMatcher {
        return (body) => {
            const message = this.inConversation(body) ? this.check(body) : null;
            if (message === null) return null;
            this.violations.push(message);
            return { error: { status: 400, type: "invalid_request_error", message } };
        };
    }
}

export const MEMORY = { category: "PROJECT_RULES", text: "Memory written while the tool ran." };
export const DAEMON_CONFIG = { memory: { auto_capture: false } };
export const CONTROL_PROMPT = "List the workspace once before project memory changes.";
const TOOL_PROMPT = "List the workspace while project memory changes.";
const KEEP_PROMPT = "Answer once more under the same memory.";
const CONTROL_CALL_ID = "toolu_memory_epoch_control";
const CALL_ID = "toolu_memory_epoch_in_flight";
const usage = { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 };

export interface MemoryEpochRun {
    mock: MockProvider;
    seed(
        anchor: string,
        objectId: string,
        category: string,
        text: string,
    ): Promise<MemoryAdmission>;
    prompt(text: string): Promise<unknown>;
    bash(command: string): Record<string, unknown>;
    /** `passes()` returns the witness session's raw `rust pass:` log lines. */
    passes?(): string[];
}

/**
 * `markerWait(flag, limitMs)` returns a shell command that polls for `flag`, sleeping 50 ms per miss, for
 * `limitMs` at the least: 600 iterations where no limit is given. The command prints `done` if `flag`
 * exists at the final check, otherwise `missing`.
 */
export function markerWait(flag: string, limitMs = 30_000): string {
    const marker = shellQuote(flag);
    const polls = Math.ceil(limitMs / 50);
    const wait = `for i in $(seq ${polls}); do [ -e ${marker} ] && break; sleep 0.05; done`;
    return `${wait}; [ -e ${marker} ] && printf done || printf missing`;
}

function toolExchange(messages: readonly unknown[], callId: string) {
    const blocks = messages.flatMap(contentOf) as Block[];
    return {
        uses: blocks.filter((block) => block.type === "tool_use" && block.id === callId),
        results: blocks.filter(
            (block) => block.type === "tool_result" && block.tool_use_id === callId,
        ),
    };
}

export function resultText(result: Block | undefined): string {
    return textOf({ content: result?.content }).replace(/\n$/, "");
}

export function inWitnessConversation(body: Body): boolean {
    const text = JSON.stringify(body.messages ?? []);
    return publishedToolName(body, "bash") !== null && text.includes(CONTROL_PROMPT);
}

export async function memoryEpochWhileToolRuns(
    run: MemoryEpochRun,
    anchor: string,
    flag: string,
): Promise<void> {
    const text = (body: Body) => JSON.stringify(body.messages ?? []);
    const inConversation = inWitnessConversation;
    const binding = new ThinkingBinding(inConversation);
    const issued = new Map<string, Block>();
    let seeded: Promise<MemoryAdmission> | undefined;
    let toolTurnOpen = false;
    const call = (body: Body, id: string, command: string, signature: string) => {
        const tool = publishedToolName(body, "bash") as string;
        const use = { type: "tool_use", id, name: tool, input: run.bash(command) };
        const thinking = { type: "thinking", thinking: "plan", signature };
        issued.set(id, use).set(signature, thinking);
        return {
            stop_reason: "tool_use" as const,
            content: binding.sign(body, [thinking, use]),
            usage,
        };
    };
    const answer = (body: Body, signature: string, reply: string) => {
        const thinking = { type: "thinking", thinking: reply, signature };
        return { content: binding.sign(body, [thinking, { type: "text", text: reply }]), usage };
    };
    run.mock.addMatcher(binding.matcher());
    run.mock.addMatcher((body) => {
        if (!inConversation(body) || text(body).includes(CONTROL_CALL_ID)) return null;
        return call(body, CONTROL_CALL_ID, "printf control", "sig-control");
    });
    run.mock.addMatcher((body) => {
        if (!inConversation(body) || text(body).includes(TOOL_PROMPT)) return null;
        return answer(body, "sig-control-after", "controlled");
    });
    run.mock.addMatcher((body) => {
        if (!toolTurnOpen || !inConversation(body) || text(body).includes(CALL_ID)) return null;
        seeded ??= run
            .seed(anchor, memoryId("memory-epoch"), MEMORY.category, MEMORY.text)
            .then((admitted) => {
                writeFileSync(flag, "");
                return admitted;
            });
        seeded.catch(() => undefined);
        return call(body, CALL_ID, markerWait(flag), "sig-in-flight");
    });
    run.mock.addMatcher((body) => {
        if (!inConversation(body) || text(body).includes(KEEP_PROMPT)) return null;
        return answer(body, "sig-after", "listed");
    });
    run.mock.setDefault({ text: "answered", usage });

    await run.prompt(CONTROL_PROMPT);
    toolTurnOpen = true;
    try {
        await run.prompt(TOOL_PROMPT);
    } finally {
        toolTurnOpen = false;
        await seeded?.catch(() => undefined);
    }
    const admitted = await seeded;
    expect([admitted?.effectiveMaturity, admitted?.visibility]).toEqual(["verified", "automatic"]);
    await run.prompt(KEEP_PROMPT);

    expect(binding.violations).toEqual([]);
    const requests = run.mock
        .requests()
        .map(({ body }) => body)
        .filter(inConversation);
    const answers = (callId: string, body: Body) =>
        toolExchange(body.messages ?? [], callId).results.length > 0;
    const first = requests.find(
        (body) => text(body).includes(TOOL_PROMPT) && !text(body).includes(CALL_ID),
    );
    const follow = requests.find(
        (body) => answers(CALL_ID, body) && !text(body).includes(KEEP_PROMPT),
    );
    const kept = requests.find((body) => text(body).includes(KEEP_PROMPT));
    if (!first || !follow || !kept) throw new Error(`missing a turn: ${requests.length} requests`);
    const m0 = textOf(first.messages?.[0]);
    expect(m0).toContain("<session-history>");
    expect(m0).not.toContain(MEMORY.text);
    expect(signedKeys(first.messages ?? [])).toEqual(["sig-control", "sig-control-after"]);

    const messages = follow.messages ?? [];
    expect(textOf(messages[0])).toBe(m0);
    expect(signedKeys(messages)).toEqual(["sig-control", "sig-control-after", "sig-in-flight"]);
    const inFlight = messages
        .flatMap(contentOf)
        .find((block) => signedKey(block) === "sig-in-flight");
    expect(withoutCacheMarker(inFlight)).toEqual(issued.get("sig-in-flight"));
    const exchange = toolExchange(messages, CALL_ID);
    expect(exchange.uses.map(withoutCacheMarker)).toEqual([issued.get(CALL_ID) ?? {}]);
    expect(exchange.results).toHaveLength(1);
    expect(exchange.results[0]?.is_error === true).toBe(false);
    expect(resultText(exchange.results[0])).toBe("done");

    expect(textOf(kept.messages?.[0])).toBe(m0);
    expect(signedKeys(kept.messages ?? [])).toEqual([
        "sig-control",
        "sig-control-after",
        "sig-in-flight",
        "sig-after",
    ]);
    if (run.passes === undefined) return;
    const isHeld = (line: string) =>
        /(?:^|\s)applied=true(?:\s|$)/.test(line) &&
        /(?:^|\s)project_memory_epoch=held(?:\s|$)/.test(line);
    const settled = (lines: string[]) => {
        const index = lines.findIndex(isHeld);
        return index >= 0 && index < lines.length - 1;
    };
    const deadline = Date.now() + 15_000;
    while (!settled(run.passes()) && Date.now() < deadline) await Bun.sleep(100);
    const lines = run.passes();
    expect(lines.filter(isHeld)).toHaveLength(1);
    expect(lines.at(-1)).toMatch(/(?:^|\s)applied=true .*project_memory_epoch=none(?:\s|$)/);
}
