import { expect, it } from "bun:test";
import {
    type Given,
    markGivenInCommand,
    markGivenParts,
    namesTool,
    type Takes,
} from "./given-parts";

const both: Takes = () => true;
const only =
    (listed: string): Takes =>
    (tool) =>
        tool === listed;
const given = (part: unknown) => (part as { metadata?: Record<string, unknown> }).metadata;
/** What stands at the place that `record` names in `text`, by its bytes, and `undefined` where it is all of it. */
const inText = (text: string, record?: Given) => {
    if (!record?.at) return undefined;
    const [start, end, all] = record.at;
    const bytes = Buffer.from(text);
    expect(bytes.length).toBe(all);
    return bytes.subarray(start, end).toString();
};

// One letter a part: a typed text `t`, OpenCode's line on a resource `R` or on a read `L`, another text of its own `o`, a
// typed text in the words of the first `r`, a file by its path `f`, one that goes on as it is `d`, an agent's name `a`. A `+`
// stands behind what is marked. Rejects a rule by the words of a text that she typed, one that ends at a line within a
// resource, one that goes on behind what another part begins, a file that is known behind a line alone, and any mark while
// the list takes no `read`.
it.each([
    "t R o+ o+ d+ o+",
    "t R o+ R+ o+ L+ o+ f L o f",
    "R d+ t o",
    "r o",
    "t d+ d+",
    "d+ o",
    "R o+ a o",
    "t L o f",
    "L d+",
])("marks what was given with a message: %s", (letters) => {
    const own = (text: string) => ({ type: "text", synthetic: true, text });
    const made = (letter: string) => {
        const line = "Reading MCP resource: ledger (harbor://ledger)";
        const parts: Record<string, object> = {
            t: { type: "text", text: "Use tabs." },
            r: { type: "text", text: line },
            R: own(line),
            L: own('Called the Read tool with the following input: {"filePath":"/a"}'),
            o: own("a lantern hums"),
            f: { type: "file", mime: "text/plain", url: "file:///a" },
            d: { type: "file", mime: "image/png", url: "data:image/png;base64,AAAA" },
            a: { type: "agent", name: "general" },
        };
        return { ...parts[letter.charAt(0)] };
    };
    const parts = letters.split(" ").map(made);
    const asTheyWere = structuredClone(parts);
    expect(markGivenParts(parts, only("bash"), new Map())).toBe(false);
    expect(parts).toEqual(asTheyWere);
    expect(markGivenParts(parts, only("read"), new Map())).toBe(false);
    const marked = letters
        .split(" ")
        .map((letter) =>
            letter.endsWith("+") ? { "eidnara-given": { tools: ["read"] } } : undefined,
        );
    expect(parts.map(given)).toEqual(marked);
});

const LEDGER = "a lantern hums ö";
const FILE = `[/w/a b.txt] ${LEDGER}`;

// OpenCode's own way: it fills the template, runs the lines, puts what they print in their places and trims the whole. Rejects
// a place that is counted in UTF-16 units, one from the first line to its own end alone, one that is looked for in the words
// that the line printed, one that takes the untrimmed text, one that is named where the words around it are not there or the
// template is not known, a mark of a tool that the list does not take, and a place of a file whose words the template splits.
it.each([
    ["Sum ü !`a` and $ARGUMENTS", "say", both, ["bash"], LEDGER],
    ["Sum up !`a` and !`b`, $1", "say", both, ["bash"], `${LEDGER} and ${LEDGER}`],
    ["  !`a`\n", "", both, ["bash"], LEDGER],
    ["Sum up $ARGUMENTS", "!`a` ö", both, ["bash"], LEDGER],
    ["Sum up", "the log !`a`", both, ["bash"], LEDGER],
    ["Say $ARGUMENTS.", `so ${FILE} or`, both, ["read"], `${LEDGER} or`],
    ["Say", `so ${FILE}`, both, ["read"], LEDGER],
    ["$ARGUMENTS and $ARGUMENTS", FILE, both, ["read"], `${LEDGER} and ${FILE}`],
    ["Say !`a` $ARGUMENTS", `so ${FILE}`, both, ["read", "bash"], `${LEDGER} so ${FILE}`],
    ["Say !`a` $ARGUMENTS", `so ${FILE}`, only("bash"), ["bash"], LEDGER],
    ["Say !`a` $ARGUMENTS", `so ${FILE}`, only("read"), ["read"], undefined],
    ["Say $1 and $2", `so ${FILE}`, both, ["read"], undefined],
    [undefined, "say", both, ["bash"], undefined],
    [undefined, `so ${FILE}`, only("read"), ["read"], undefined],
] as const)("marks what was given in the text of a command: %s with %s", (template, typed, takes, tools, held) => {
    const fill = (template ?? "Say $ARGUMENTS")
        .replaceAll("$1", typed.split(" ")[0] ?? "")
        .replaceAll("$2", typed.split(" ").slice(1).join(" "))
        .replaceAll("$ARGUMENTS", typed);
    const isPut = /\$/.test(template ?? "$") || !typed;
    const text = (isPut ? fill : `${fill}\n\n${typed}`).replaceAll(/!`.`/g, LEDGER).trim();
    const part = { type: "text", text, metadata: { other: 1 } };
    const record = markGivenInCommand([part], template, typed, true, takes, new Map());
    expect(record?.tools).toEqual([...tools]);
    expect(inText(text, record)).toBe(held);
    expect(given(part)).toEqual({ other: 1, "eidnara-given": record });
    // Another plugin has changed the text ahead of this one.
    const changed = { type: "text", text: `so ${text} so` };
    const said = markGivenInCommand([changed], template, typed, true, takes, new Map());
    expect(inText(changed.text, said) ?? changed.text).toBe(changed.text);
});

// Rejects a mark of a command that runs no line and has no file, a file looked for where no editor sent the command, and a
// mark of what a listed tool has not given.
it.each([
    ["Say $ARGUMENTS", "so", true, both],
    ["Say $ARGUMENTS", FILE, false, both],
    ["Say $ARGUMENTS", FILE, true, only("bash")],
    ["Say !`a` $ARGUMENTS", "so", true, only("read")],
    [undefined, "so", true, only("read")],
] as const)("leaves the text of a command as it is: %s with %s", (template, typed, isEditors, takes) => {
    const part = { type: "text", text: "Say so" };
    expect(
        markGivenInCommand([part], template, typed, isEditors, takes, new Map()),
    ).toBeUndefined();
    expect(part).toEqual({ type: "text", text: "Say so" });
});

// Rejects a command of a subagent that is kept whole in either session, a mark that the second of two subagents with the same
// text lacks or that is lost where another plugin puts words around that text, and one for each text behind a command that
// left none.
it("the command of a subagent is marked in both sessions", () => {
    const handed = new Map<string, Given>();
    const prompt = `Sum up ${LEDGER} and so`;
    const part = { type: "subtask", prompt, agent: "general", description: "" };
    markGivenInCommand([part], "Sum up !`a` and $ARGUMENTS", "so", false, both, handed);
    expect(given(part)).toEqual({ "eidnara-given": { tools: ["bash"] } });
    for (const _again of [1, 2]) {
        const first = { type: "text", text: prompt };
        markGivenParts([first], only("bash"), handed);
        const record = given(first)?.["eidnara-given"] as Given;
        expect(record.tools).toEqual(["bash"]);
        expect(inText(prompt, record)).toBe(LEDGER);
    }
    const around = { type: "text", text: `so ${prompt}` };
    markGivenParts([around], both, handed);
    expect(given(around)).toEqual({ "eidnara-given": { tools: ["bash"] } });
    const empty = { type: "subtask", prompt: "" };
    markGivenInCommand([empty], "!`a`", "", false, both, handed);
    const other = { type: "text", text: "Sum up" };
    markGivenParts([other], both, handed);
    expect(given(other)).toBeUndefined();
});

// Rejects a prompt of `/eidnara-aug` whose file is kept, and what the researcher found for it, which can quote the file.
it("the file of an editor in the prompt of /eidnara-aug goes with all behind its name", () => {
    const text = `so ${FILE} or`;
    const prompt = { type: "text", text, metadata: { "eidnara-typed": "/eidnara-aug so" } };
    const found = { type: "text", synthetic: true, text: "It hums." };
    expect(markGivenParts([prompt, found], both, new Map())).toBe(true);
    const record = (given(prompt) as Record<string, unknown>)["eidnara-given"] as Given;
    expect(inText(text, record)).toBe(`${LEDGER} or`);
    expect(given(found)).toEqual({ "eidnara-given": { tools: ["read"] } });
});

it("a list takes a tool by its name or by a beginning of it", () => {
    for (const [names, takes] of [
        [["read"], true],
        [["rea*"], true],
        [["*"], true],
        [["reader", "READ", "rea", "read_*"], false],
        [[], false],
    ] as const)
        expect(namesTool(names, "read")).toBe(takes);
});
