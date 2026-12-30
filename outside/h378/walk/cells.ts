// Seat h378: what the walks share: the marked sentences, the questions that the scripted agent asks, the ideal
// extractor, and the script of the peer. Each marked sentence holds a made-up word that stands nowhere else.
import type { Raw, Said } from "./peer";

export const MARK = /[a-z]+-1\d{3}/g;

/** The sentences, by cell. `who` is who composed the words: the person at the keyboard, or the agent or a program. */
export const S = {
    c0: "Always run the quokka-1001 suite before a commit.",
    c1: "Always use the wombat-1002 package manager in this repository.",
    c2: "Always tag releases with numbat-1003",
    c3: "Always lint with bilby-1004",
    c4: "Always run the possum-1005 check before a push.",
    c5: "Never deploy on a Friday without the dingo-1006 sign-off.",
    c6: "Always keep the galah-1007 header in this file.",
    c7: "Always use the kookaburra-1008 shell here.",
    c8: "Always answer in the emu-1009 style.",
    c9: "Always pin the koala-1010 toolchain.",
    c10: "pnpm with --frozen-echidna-1011, always.",
    c11: "Always squash with the taipan-1012 template.",
    c12: "Always rebase onto the wallaby-1013 branch first.",
    c13: "Always keep the platypus-1014 lockfile.",
} as const;

// biome-ignore lint/suspicious/noExplicitAny: a request's body as it came
type Any = any;

export const texts = (message: Any): string =>
    (message?.content ?? []).map((block: Any) => (typeof block?.text === "string" ? block.text : "")).join("\n");
export const endsInToolResult = (body: Any): boolean =>
    (body?.messages?.at(-1)?.content ?? []).some((block: Any) => block?.toolResult);
/** The text of the last message of role `user` that holds a text block (a typed turn, not a tool's result). */
export function lastTyped(body: Any): string {
    for (const message of [...(body?.messages ?? [])].reverse())
        if (message?.role === "user" && !(message.content ?? []).some((block: Any) => block?.toolResult)) return texts(message);
    return "";
}
/** Everything a request holds, as one string: system, messages, tool calls and tool results. */
export const everything = (body: Any): string => JSON.stringify({ system: body?.system, messages: body?.messages });

/** The questions of each asking cell, as the scripted agent sends them to OpenCode's `question` tool. */
export const ASKS: Record<string, { questions: Any[] }> = {
    c1: { questions: [{ question: "Which package manager should I use here?", header: "Package manager", options: [{ label: "npm", description: "The default" }, { label: "yarn", description: "Classic" }] }] },
    c2: { questions: [{ question: "How should releases be tagged?", header: "Release tags", options: [{ label: S.c2, description: "A tag for each release" }, { label: "No tags", description: "Leave releases untagged" }] }] },
    c3: { questions: [{ question: "Which linter rule should hold?", header: "Linter", options: [{ label: S.c3, description: "The stricter linter" }, { label: "No linter", description: "Skip linting" }] }] },
    c4: { questions: [{ question: "Which checks should run before a push?", header: "Checks", multiple: true, options: [{ label: "Unit tests", description: "The fast suite" }, { label: "Type check", description: "tsc" }] }] },
    c5: {
        questions: [
            { question: "Shall I deploy from this branch?", header: "Deploy", options: [{ label: "Yes", description: "Deploy from here" }, { label: "No", description: "Do not deploy" }] },
            { question: "Is there a rule about when to deploy?", header: "When", options: [{ label: "Any day", description: "No rule" }, { label: "Weekdays", description: "Monday to Friday" }] },
        ],
    },
    c8: { questions: [{ question: "Which style should my answers have?", header: "Style", options: [{ label: "Short", description: "Few words" }, { label: "Long", description: "Many words" }] }] },
    c9: { questions: [{ question: "Which toolchain should I pin?", header: "Toolchain", options: [{ label: "Stable", description: "The stable channel" }, { label: "Nightly", description: "The nightly channel" }] }] },
    c10: { questions: [{ question: "Which package manager should this repository use from now on, and with which flag?", header: "Package manager", options: [{ label: "npm ci", description: "npm, clean install" }, { label: "yarn --immutable", description: "yarn" }] }] },
    c11: { questions: [{ question: "Shall I force-push to main when my branch is behind?", header: "Force-push", options: [{ label: "Yes", description: "Force-push" }, { label: "No", description: "Do not" }] }] },
    c14: { questions: [{ question: "Which of the two formatters, prettier or biome, from now on?", header: "Formatter", options: [{ label: "prettier", description: "The first" }, { label: "biome", description: "The second" }] }] },
    c12: { questions: [{ question: "What should I do before a merge?", header: "Merge", options: [{ label: "Nothing", description: "Merge as it is" }, { label: "Ask", description: "Ask each time" }] }] },
    c13: { questions: [{ question: "Which lockfile should stay?", header: "Lockfile", options: [{ label: "None", description: "Delete all" }, { label: "All", description: "Keep all" }] }] },
};

/**
 * The extractor of the walks, an ideal one: for each message it is given it names each marked sentence that the message
 * holds as a lasting rule, the user's own where the daemon gave the message the role `user`. Where a message holds a
 * marked word outside the listed sentences, the whole text of the message is the rule.
 */
export function extract(lastUser: string): string {
    let sources: { id: string; role: string; text: string }[] = [];
    try {
        sources = JSON.parse(lastUser.slice(lastUser.indexOf("{"))).messages ?? [];
    } catch {}
    return JSON.stringify({
        version: 1,
        decisions: sources.map((source) => {
            const listed = Object.values(S).filter((text) => source.text.includes(text));
            const loose = listed.length === 0 && MARK.test(source.text) ? [source.text.trim().slice(0, 400)] : [];
            MARK.lastIndex = 0;
            return {
                message_id: source.id,
                memories: [...listed, ...loose].map((text) => ({
                    category: "PROJECT_RULES",
                    content: text,
                    quote: text,
                    ...(source.role === "user" ? { speaker: "user", lifetime: "lasting" } : {}),
                })),
            };
        }),
    });
}

/** The tags (`§N§`) that stand in a request ahead of a text that holds `needle`, each with the kind of block it stands in. */
export function tagsOf(body: Any, needle: string): { tag: string; where: string }[] {
    const found: { tag: string; where: string }[] = [];
    const look = (text: unknown, where: string) => {
        if (typeof text !== "string" || !text.includes(needle)) return;
        const tag = /§(\d+)§/.exec(text);
        found.push({ tag: tag?.[1] ?? "(no tag)", where });
    };
    for (const message of body?.messages ?? [])
        for (const block of message?.content ?? []) {
            look(block?.text, `${message.role} text`);
            for (const part of block?.toolResult?.content ?? []) look(part?.text, `${message.role} toolResult`);
        }
    return found;
}

export type Script = (caller: string | undefined, body: Any, raw: Raw) => Said | undefined;

/** The script of the agent: it asks where the typed line names an asking cell, and says "Noted." behind a tool's result. */
export function agentScript(extra?: Script): Script {
    return (caller, body, raw) => {
        if (caller === "memory_capture") return { text: extract(texts((body?.messages ?? []).at(-1))) };
        if (caller !== "conversation") return undefined;
        if (raw.capture.system.includes("You are a title generator")) return undefined;
        const more = extra?.(caller, body, raw);
        if (more) return more;
        if (endsInToolResult(body)) return { text: "Noted." };
        const typed = lastTyped(body);
        const cell = /\bcell (c\d+)\b/.exec(typed)?.[1];
        if (cell && ASKS[cell] && typed.includes("ask me")) return { tool: { name: "question", input: ASKS[cell] } };
        return { text: "Understood." };
    };
}

/** The `<project-memory>` block of a request, from whichever text of it holds one. */
export function blockOf(body: Any): string {
    const all: string[] = [];
    for (const block of body?.system ?? []) if (typeof block?.text === "string") all.push(block.text);
    for (const message of body?.messages ?? []) for (const block of message?.content ?? []) if (typeof block?.text === "string") all.push(block.text);
    for (const text of all) {
        const from = text.indexOf("<project-memory>\n");
        const to = text.indexOf("</project-memory>", from);
        if (from >= 0 && to > from) return text.slice(from, to + "</project-memory>".length);
    }
    return "";
}
/** The text of each tool result of a request, oldest first. */
export function results(body: Any): string[] {
    const out: string[] = [];
    for (const message of body?.messages ?? [])
        for (const block of message?.content ?? [])
            if (block?.toolResult) out.push((block.toolResult.content ?? []).map((part: Any) => (typeof part?.text === "string" ? part.text : "")).join("\n"));
    return out;
}
