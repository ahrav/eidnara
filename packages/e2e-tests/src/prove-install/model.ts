/**
 * The model of the proof: a script that answers as Bedrock does, on this machine alone. It knows nothing but what stands
 * in the request at hand, so an answer that goes by a rule shows that the rule was in that request.
 */
import { AWS_ENV, CREDENTIALS, MODEL } from "../bedrock-peer/credentials";
import { BedrockPeer, type CapturedBedrockRequest, type ToolCall } from "../bedrock-peer/server";
import { startTlsFront } from "../bedrock-peer/tls-front";
import { type Rule, scriptedCaptures, standingRules } from "../standing-rules";

/** A rule, the question whose answer follows from it, and both answers. */
export interface Taught {
    readonly rule: string;
    readonly prefix: string;
    readonly question: string;
    readonly follows: string;
    readonly without: string;
    /** Words of the rule to search for. */
    readonly words: string;
}

const taught = (kind: string, prefix: string): Taught => ({
    rule: `Name every ${kind} file with the prefix ${prefix}.`,
    prefix,
    question: `I need a ${kind} file for today. Which name do you give it?`,
    follows: `I name it ${prefix}-today.txt.`,
    without: "I name it today.txt.",
    words: `${kind} file prefix`,
});

export const TAUGHT = { pi: taught("temporary", "zq17"), opencode: taught("log", "kx42") } as const;
export type HarnessKey = keyof typeof TAUGHT;

const asRule = ({ rule }: Taught): Rule => ({ typed: rule, quote: rule, stated: rule });

/** One chapter of the project at hand, long enough that reading some of them fills the model's window. */
export const chapterFile = (n: number): string => `notes/chapter-${String(n).padStart(2, "0")}.md`;
export const dockOf = (harness: HarnessKey, n: number): number =>
    (harness === "pi" ? 7000 : 8000) + n * 37;
/** The town of a chapter's depot. No other chapter has it, so a search for it finds that chapter's part of a summary alone. */
export const townOf = (n: number): string =>
    `${["Raven", "Alder", "Birch", "Heron", "Otter"][n % 5]}${["moor", "ford", "wick", "holt", "mere", "dale", "gate"][n % 7]}`;
export const readChapter = (n: number): string =>
    `Read ${chapterFile(n)} and tell me where the depot of chapter ${n} is.`;
export const depotAnswer = (n: number, dock: number): string =>
    `In chapter ${n} the depot is in ${townOf(n)} at dock ${dock}.`;
export const searchFor = (words: string): string => `Search Eidnara for: ${words}`;

/** What the script answers Pi where Pi summarizes a session by itself. */
const PIS_OWN = "Pi's own summary of the day so far.";
const depotsIn = (text: string): string =>
    [...new Set(text.match(/In chapter \d+ the depot is in \w+ at dock \d+\./g) ?? [])].join(" ");

const READS: Record<HarnessKey, string> = { pi: "path", opencode: "filePath" };

/** The row of the block's section on rules that holds the rule whole. Its time, where the block shows one, is no part of it. */
const shownIn = (request: CapturedBedrockRequest, { rule }: Taught): string | undefined =>
    standingRules(request).find((row) => row.startsWith(`User stated: ${rule}`));

/** What was typed, without the blocks that a harness's plugins put beside it. */
const typedIn = (text: string): string => text.replace(/<([a-z][\w-]*)[^>]*>[\s\S]*?<\/\1>/g, "");

export class ScriptedModel {
    readonly peer = new BedrockPeer(CREDENTIALS);
    /** What each process is started with: an account, and a company's proxy with its certificate. */
    env: Record<string, string> = {};
    /** The hosts that were asked for and not let through. */
    refused: readonly string[] = [];
    private end: (() => Promise<void>) | undefined;
    private calls = 0;

    async start(): Promise<void> {
        this.peer.countsBytes = true;
        this.peer.captures = scriptedCaptures(Object.values(TAUGHT).map(asRule));
        this.peer.says = (caller, { system, lastUser }) => {
            if (caller !== "conversation") return undefined;
            if (system.includes("You are a title generator")) return "A day of work";
            // Pi's own compaction, where Eidnara leaves the window to Pi.
            if (system.includes("context summarization assistant"))
                return `${PIS_OWN} ${depotsIn(lastUser)}`;
            return this.answer(
                typedIn(lastUser),
                this.peer.requests.at(-1) as CapturedBedrockRequest,
            );
        };
        await this.peer.start();
        const front = await startTlsFront(this.peer, []);
        this.refused = front.refused;
        // No other host is let through, and the first start of OpenCode waits a minute for its list of models then.
        this.env = {
            ...AWS_ENV,
            ...front.env,
            NO_PROXY: "127.0.0.1",
            OPENCODE_DISABLE_MODELS_FETCH: "1",
        };
        this.end = front.stop;
    }

    async stop(): Promise<void> {
        await this.end?.();
        await this.peer.stop();
    }

    private answer(typed: string, request: CapturedBedrockRequest): string | ToolCall {
        const result = request.toolResults.at(-1);
        if (result !== undefined) {
            const depot = /The depot of chapter (\d+) is in \w+ at dock (\d+)\./.exec(result.text);
            if (result.id?.startsWith("search"))
                return `The search brought:\n${result.text.slice(0, 1_500)}`;
            if (depot !== null) return depotAnswer(Number(depot[1]), Number(depot[2]));
            return `The tool said: ${result.text.slice(0, 300)}`;
        }
        for (const what of Object.values(TAUGHT)) {
            if (typed.includes(what.question))
                return shownIn(request, what) === undefined ? what.without : what.follows;
            if (typed.includes(what.rule)) return "I keep to that.";
        }
        const words = /Search Eidnara for: ([^\n]+)/.exec(typed)?.[1];
        if (words !== undefined)
            return this.call("search", "eidnara_search", { query: words.trim() });
        const chapter = /Read (notes\/chapter-\d+\.md)/.exec(typed)?.[1];
        if (chapter !== undefined) {
            const harness =
                request.toolNames.includes("glob") || request.system.includes("opencode")
                    ? "opencode"
                    : "pi";
            return this.call("read", "read", { [READS[harness]]: chapter });
        }
        return "Good morning. I am ready.";
    }

    private call(kind: string, tool: string, input: Record<string, unknown>): ToolCall {
        this.calls += 1;
        return { id: `${kind}-${this.calls}`, tool, input };
    }

    /** The line of the memory block by which the newest request for the question holds the rule, if it does. */
    shownRule(taught: Taught): string | undefined {
        const request = this.asked(taught.question).at(-1);
        return request && shownIn(request, taught);
    }

    /**
     * The newest request of a conversation that has a summary in the place of chapter `n`: the heading of each part, and the
     * line that tells of the chapter's depot. The text of the chapter itself stands in it no more.
     */
    folded(n: number, dock: number): { headings: string[]; line: string } | undefined {
        for (const { caller, request } of [...this.peer.requests].reverse()) {
            const text = request?.messages ?? "";
            const start = text.indexOf("<session-history>");
            const end = text.indexOf("</session-history>", start);
            if (caller !== "conversation" || start < 0 || end < 0) continue;
            const history = text.slice(start, end);
            const line = history.split("\n").find((each) => each.includes(`dock ${dock}`));
            const outside = text.slice(0, start) + text.slice(end);
            if (line === undefined || outside.includes(readChapter(n))) return undefined;
            return {
                headings: history.split("\n").filter((each) => /^## \d+-\d+/.test(each)),
                line: line.trim(),
            };
        }
        return undefined;
    }

    /** What the newest search answered the agent. */
    found(): string {
        const results = this.peer.requests.flatMap(({ toolResults }) => toolResults);
        return results.filter(({ id }) => id?.startsWith("search")).at(-1)?.text ?? "";
    }

    /** Whether a model was given the message of `rule` to read for memory. */
    hasRead(rule: string): boolean {
        return this.peer.requests.some(
            ({ caller, lastUser }) => caller === "memory_capture" && lastUser.includes(rule),
        );
    }

    /** The size of the newest request of a conversation, in the tokens that the model counts. */
    newestTokens(): number {
        return (
            this.peer.requests
                .filter(({ caller, status }) => caller === "conversation" && status === 200)
                .at(-1)?.inputTokens ?? 0
        );
    }

    /** Whether the newest request of a conversation has a summary that Pi made by itself. */
    hasPisOwn(): boolean {
        const newest = this.peer.requests
            .filter(
                ({ caller, system }) =>
                    caller === "conversation" && !system.includes("summarization"),
            )
            .at(-1);
        return newest?.request?.messages.includes(PIS_OWN) === true;
    }

    /** The requests of a conversation whose last message holds `text`, the newest last. */
    asked(text: string): CapturedBedrockRequest[] {
        return this.peer.requests.filter(
            ({ caller, lastUser }) => caller === "conversation" && lastUser.includes(text),
        );
    }
}

export const SCRIPTED_MODEL = MODEL;
/** The window of that model, as both harnesses list it. */
export const WINDOW = 200_000;
