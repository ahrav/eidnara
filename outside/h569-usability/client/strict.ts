// The JSON form of an answer, read as docs/portable-contract.md ("Evolution", "The JSON form of an answer") has a
// client read it: a defined member held twice, a lone surrogate's escape in a defined text or in a member name, and
// an integer written with a fraction or an exponent are not what a JSON library reports, so the line is parsed here.
export class Undecodable extends Error {}
type Node =
    | { t: "o"; members: [string, Node, boolean][] } // name, value, whether the name held a lone surrogate
    | { t: "a"; entries: Node[] }
    | { t: "s"; value: string; lone: boolean }
    | { t: "n"; raw: string }
    | { t: "l"; value: boolean | null };

export function parse(text: string): Node {
    let at = 0;
    const fail = (): never => { throw new Undecodable("no JSON"); };
    const space = () => { while (at < text.length && " \t\n\r".includes(text[at])) at++; };
    function string(): { value: string; lone: boolean } {
        at++; // the opening quote
        let value = "";
        let lone = false;
        for (;;) {
            if (at >= text.length) fail();
            const c = text[at++];
            if (c === '"') break;
            if (c < " ") fail();
            if (c !== "\\") { value += c; continue; }
            const e = text[at++];
            const plain = { '"': '"', "\\": "\\", "/": "/", b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" }[e];
            if (plain !== undefined) { value += plain; continue; }
            if (e !== "u" || !/^[0-9a-fA-F]{4}$/.test(text.slice(at, at + 4))) fail();
            const unit = Number.parseInt(text.slice(at, at + 4), 16);
            at += 4;
            const low = /^\\u[dD][c-fC-F][0-9a-fA-F]{2}$/.test(text.slice(at, at + 6));
            if (unit >= 0xd800 && unit <= 0xdbff && low) {
                value += String.fromCharCode(unit, Number.parseInt(text.slice(at + 2, at + 6), 16));
                at += 6;
            } else {
                if (unit >= 0xd800 && unit <= 0xdfff) lone = true;
                value += String.fromCharCode(unit);
            }
        }
        return { value, lone };
    }
    function value(): Node {
        space();
        const c = text[at];
        if (c === "{") {
            at++;
            const members: [string, Node, boolean][] = [];
            space();
            if (text[at] === "}") { at++; return { t: "o", members }; }
            for (;;) {
                space();
                if (text[at] !== '"') fail();
                const name = string();
                space();
                if (text[at++] !== ":") fail();
                members.push([name.value, value(), name.lone]);
                space();
                const next = text[at++];
                if (next === "}") return { t: "o", members };
                if (next !== ",") fail();
            }
        }
        if (c === "[") {
            at++;
            const entries: Node[] = [];
            space();
            if (text[at] === "]") { at++; return { t: "a", entries }; }
            for (;;) {
                entries.push(value());
                space();
                const next = text[at++];
                if (next === "]") return { t: "a", entries };
                if (next !== ",") fail();
            }
        }
        if (c === '"') return { t: "s", ...string() };
        for (const [word, literal] of [["true", true], ["false", false], ["null", null]] as const) {
            if (text.startsWith(word, at)) { at += word.length; return { t: "l", value: literal }; }
        }
        const number = /^-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/.exec(text.slice(at, at + 400));
        if (!number) return fail();
        at += number[0].length;
        return { t: "n", raw: number[0] };
    }
    const root = value();
    space();
    if (at !== text.length) fail();
    return root;
}

export type Schema = "s" | "n" | "b" | { list: Schema } | { object: Record<string, Schema> };
/** What stands where the contract defines another JSON type: no value of its field, of no type a decoder takes. */
export const WRONG = Symbol("no value of its field");

/** The defined members of a line as plain values. Every other member is passed over, whatever it holds. */
export function keep(node: Node, schema: Schema): unknown {
    if (schema === "s") {
        if (node.t !== "s") return WRONG;
        if (node.lone) throw new Undecodable("a lone surrogate in a defined text");
        return node.value;
    }
    if (schema === "n") return node.t === "n" && /^(0|[1-9][0-9]*)$/.test(node.raw) ? Number(node.raw) : WRONG;
    if (schema === "b") return node.t === "l" && node.value !== null ? node.value : WRONG;
    if ("list" in schema) return node.t === "a" ? node.entries.map((entry) => keep(entry, schema.list)) : WRONG;
    if (node.t !== "o") return WRONG;
    const out: Record<string, unknown> = {};
    for (const [name, value, lone] of node.members) {
        if (lone) throw new Undecodable("a lone surrogate in a member's name");
        if (!(name in schema.object)) continue;
        if (name in out) throw new Undecodable(`${name} held twice`);
        out[name] = keep(value, schema.object[name]);
    }
    return out;
}

const provenance: Schema = { object: { source_kind: "s", lineage: "s", label: "s", scope: "s", author: "s", applies_to: "s" } };
const result: Schema = { object: { source: "s", key: "s", revision: "n", label: "s", provenance } };
const report: Schema = { object: { source: "s", outcome: "s", gap: "s", freshness: "s" } };
const capability: Schema = { object: { source: "s", operations: { list: "s" }, candidates: "b", retention: "s" } };
const unsupported: Schema = { object: { operation: "s", reason: "s" } };
const content: Schema = { object: { category: "s", summary: "s", rationale: "s" } };
export const REFUSAL: Schema = { object: { request_id: "s", refusal: "s", versions: { list: "n" } } };
export const ANSWERS: Record<string, Schema> = {
    bind: { object: { request_id: "s", version: "n", handle: "s", capabilities: { list: capability },
        unsupported: { list: unsupported }, scope: { object: { workspace: "s", principal: "s" } } } },
    find: { object: { request_id: "s", results: { list: result }, sources: { list: report } } },
    read: { object: { request_id: "s", outcome: "s", revision: "n", key: "s", content, provenance } },
    write: { object: { request_id: "s", outcome: "s", key: "s", revision: "n" } },
    capture: { object: { request_id: "s", outcome: "s", work_id: "s", system: "s", prompt: "s",
        max_output_tokens: "n", lease_ms: "n" } },
    reach: { object: { request_id: "s", outcome: "s" } },
    end: { object: { request_id: "s", outcome: "s" } },
};

/** One answer line's defined members, or `undefined` where the line is undecodable. */
export function line(text: string, operation: string): Record<string, unknown> | undefined {
    try {
        const root = parse(text);
        if (root.t !== "o") return undefined;
        const refused = root.members.some(([name]) => name === "refusal");
        const kept = keep(root, refused ? REFUSAL : ANSWERS[operation]);
        return kept as Record<string, unknown>;
    } catch {
        return undefined;
    }
}
