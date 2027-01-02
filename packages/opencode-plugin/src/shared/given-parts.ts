import { attachedFrom, TYPED_RECORD } from "./memory-capture";
import { isRecord } from "./record-type-guard";

/** The key of the record on a part of a message that holds what a listed tool could have read or printed. */
const GIVEN = "eidnara-given";
/**
 * What the record says: the tools whose result the part counts as, and where in its text that result stands, as the bytes of
 * UTF-8 ahead of it, those up to its end, and those of the whole text. Without the three it is all of the part.
 */
export interface Given {
    tools: string[];
    at?: [number, number, number];
}
/** Whether the user's list of transient tools takes a tool. */
export type Takes = (tool: "read" | "bash") => boolean;

/** What OpenCode 1.19.6 writes ahead of what it read of an MCP resource. */
const READS_RESOURCE = "Reading MCP resource: ";
/** What OpenCode 1.19.6 runs in a command's text. */
const SHELL_LINE = /!`[^`]+`/g;
const TYPED_WORDS = /(?:\[Image\s+\d+\]|"[^"]*"|'[^']*'|[^\s"']+)/gi;
const TYPED_WORD_IN = /\$\d/;
/** The prompts that are kept until their subagents have begun. */
const MAX_HANDED = 32;

/** Whether `names`, a list of transient tools, takes `tool`. */
export const namesTool = (names: readonly string[], tool: string): boolean =>
    names.some((name) => (name.endsWith("*") ? tool.startsWith(name.slice(0, -1)) : name === tool));

/** The text of a command as OpenCode 1.19.6 fills it ahead of its shell lines, by its own rule: each `$N` takes a typed word, the highest the rest, then `$ARGUMENTS` the whole; where the template has neither, the words follow it. */
function filledCommand(template: string, typed: string): string {
    const words = (typed.match(TYPED_WORDS) ?? []).map((word) => word.replace(/^["']|["']$/g, ""));
    const last = Math.max(0, ...Array.from(template.matchAll(/\$(\d+)/g), ([, at]) => Number(at)));
    const word = (n: number) => (n === last ? words.slice(n - 1).join(" ") : (words[n - 1] ?? ""));
    const filled = template.replaceAll(/\$(\d+)/g, (_, at) => word(Number(at)));
    const isGiven =
        TYPED_WORD_IN.test(template) || template.includes("$ARGUMENTS") || !typed.trim();
    return isGiven ? filled.replaceAll("$ARGUMENTS", typed) : `${filled}\n\n${typed}`;
}

/** Whether OpenCode runs a shell line in the text of a command. */
export const runsShellLine = (template: string, typed: string): boolean =>
    filledCommand(template, typed).search(SHELL_LINE) >= 0;

/** Takes `given` down on `part`. OpenCode stores it with the part, hands it to no model and copies it into a fork. */
function mark(part: Record<string, unknown>, given: Given): void {
    part.metadata = { ...(isRecord(part.metadata) ? part.metadata : {}), [GIVEN]: given };
}

const isResource = (part: Record<string, unknown>): boolean =>
    part.type === "text" && !!part.synthetic && String(part.text).startsWith(READS_RESOURCE);

/** Whether OpenCode read an MCP resource for a message of `parts`. */
export const readsResource = (parts: readonly unknown[]): boolean =>
    parts.some((part) => isRecord(part) && isResource(part));

/** `start` and `end`, two places in `text`, as a record has them. */
const placed = (text: string, start: number, end: number): Given["at"] => [
    Buffer.byteLength(text.slice(0, start)),
    Buffer.byteLength(text.slice(0, end)),
    Buffer.byteLength(text),
];

/**
 * Marks what was given with a message in its `parts`, as `chat.message` has them: each file that goes on as it is, and what
 * was read of an MCP resource, which is each text of OpenCode's own behind its line on one. A resource can hold such a line
 * too, so a later one ends nothing. In the prompt of `/eidnara-aug` it is all behind the name of the first file that an
 * editor put into it, and what was found for that prompt. The first message of a subagent takes what its command left in
 * `handed` under its text, and goes whole where another plugin has put words around that. Answers whether words of the
 * person's can go with it.
 */
export function markGivenParts(
    parts: Iterable<unknown>,
    takes: Takes,
    handed: ReadonlyMap<string, Given>,
): boolean {
    let [isBehind, isDoubtful] = [false, false];
    for (const part of parts) {
        if (!isRecord(part)) continue;
        const text = part.type === "text" ? String(part.text) : undefined;
        const [prompt, given] = [...handed].find(([prompt]) => text?.includes(prompt)) ?? [];
        if (given) mark(part, prompt === text ? given : { tools: given.tools });
        if (!takes("read")) continue;
        const line = isRecord(part.metadata) ? part.metadata[TYPED_RECORD] : undefined;
        const from = /^\/eidnara-aug\b/.test(String(line)) ? attachedFrom(text ?? "") : undefined;
        const isFile = part.type === "file" && String(part.url).startsWith("data:");
        if (text !== undefined && from !== undefined) {
            mark(part, { tools: ["read"], at: placed(text, from, text.length) });
            isBehind = isDoubtful = true;
        } else if (isFile || (isBehind && text !== undefined && part.synthetic))
            mark(part, { tools: ["read"] });
        else isBehind = isResource(part);
    }
    return isDoubtful;
}

/**
 * Marks in the text of a command what its shell lines printed, and what stands behind the name of the first file that an
 * editor put among the words `typed`. OpenCode keeps no trace of either, but the words ahead of the first and behind the last
 * are known, and it is what stands between them. Where they are not there, or the `template` is not known, it is the whole
 * text. The command of a subagent goes to it as a text of its own, so its mark goes into `handed`.
 */
export function markGivenInCommand(
    parts: Iterable<unknown>,
    template: string | undefined,
    typed: string,
    isEditors: boolean,
    takes: Takes,
    handed: Map<string, Given>,
): Given | undefined {
    const from = isEditors && takes("read") ? attachedFrom(typed) : undefined;
    const attached = from === undefined ? "" : typed.slice(from);
    const filled = template === undefined ? undefined : filledCommand(template, typed);
    const lines = takes("bash") ? [...(filled ?? "").matchAll(SHELL_LINE)] : [];
    const tools = [
        ...(attached ? ["read"] : []),
        ...(takes("bash") && (filled === undefined || lines.length > 0) ? ["bash"] : []),
    ];
    if (tools.length === 0) return undefined;
    const starts = lines.map(({ index }) => index);
    const ends = lines.map(({ 0: line, index }) => index + line.length);
    if (filled !== undefined && attached) {
        starts.push(filled.indexOf(attached));
        ends.push(filled.lastIndexOf(attached) + attached.length);
    }
    const isKnown =
        filled !== undefined &&
        Math.min(...starts) >= 0 &&
        !(attached && TYPED_WORD_IN.test(template ?? ""));
    const ahead = isKnown ? filled.slice(0, Math.min(...starts)).trimStart() : "";
    const behind = isKnown ? filled.slice(Math.max(...ends)).trimEnd() : "";
    const givenIn = (text: string): Given => {
        const end = text.length - behind.length;
        const fits =
            isKnown && ahead.length <= end && text.startsWith(ahead) && text.endsWith(behind);
        return fits ? { tools, at: placed(text, ahead.length, end) } : { tools };
    };
    for (const part of parts) {
        if (!isRecord(part) || part.synthetic) continue;
        const isHanded = part.type === "subtask";
        if (!isHanded && part.type !== "text") continue;
        const text = String(isHanded ? part.prompt : part.text);
        const given = givenIn(text);
        mark(part, isHanded ? { tools } : given);
        if (isHanded && text) handed.set(text, given);
        if (handed.size > MAX_HANDED) handed.delete(String(handed.keys().next().value));
        return given;
    }
    return undefined;
}
