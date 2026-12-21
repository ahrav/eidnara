// A prototype of a citation by symbol for Rust sources, beside the line citations that
// `scripts/check-doc-anchors.ts` checks.
//
// A symbol anchor names an item of a Rust file, and optionally lines counted from the item's first line:
//
//   crates/kernel/src/open.rs::open_reader            the item
//   crates/kernel/src/open.rs::Pool::take:12-15       lines 12 to 15 of the item, its first line being 1
//
// The name joins the names of the enclosing items with `::`. An impl block's items are named through its
// self type (`Pool::take`), through `Type@Trait` where the block implements a trait and the short name is
// not the only one (`Pool@Drop::drop`), and the block itself is `impl-Pool` or `impl-Pool@Drop`. A macro
// invocation at module level is `name!`. An item's first line is the first line of its doc comment or
// attributes where it has them.
//
// Usage:
//   bun scripts/doc-symbol-anchors.ts check [<base-ref>]            every symbol anchor of tracked Markdown names
//                                                                   one item at HEAD, and the lines it named at
//                                                                   the base
//   bun scripts/doc-symbol-anchors.ts convert [--write] <doc.md>... count, and with --write rewrite, the line
//                                                                   anchors into Rust files that a symbol
//                                                                   anchor stands for
//   bun scripts/doc-symbol-anchors.ts resolve <anchor>              print the lines an anchor names at HEAD

import { type Entry, findAnchors, gitRepository, type Hunk, mapRange, parseHunks, type Report, type Repository, resolveAnchor } from "./check-doc-anchors";

export interface Item {
    /** The names of the enclosing items and the item's own, joined with `::`; an impl block by its self type. */
    path: string;
    /** `path` with each trait impl block written `<Type as Trait>`. */
    qualified: string;
    kind: "fn" | "struct" | "enum" | "union" | "trait" | "impl" | "mod" | "const" | "static" | "type" | "macro";
    /** The item's first line, its doc comment and attributes included, and its last line; both 1-based. */
    start: number;
    end: number;
}

interface Token {
    /** `doc` is an outer doc comment, which starts an item as an attribute does. */
    type: "ident" | "punct" | "literal" | "lifetime" | "doc";
    text: string;
    line: number;
}

const IDENT_START = /[\p{L}_]/u;
const IDENT_PART = /[\p{L}\p{N}_]/u;

/** The tokens of a Rust source; comments, inner doc comments and white space are left out. */
function tokens(source: string): Token[] {
    const out: Token[] = [];
    let line = 1;
    let at = 0;
    const length = source.length;
    const skipString = (from: number): number => {
        // `from` is the index after the opening quote.
        let index = from;
        while (index < length && source[index] !== '"') {
            if (source[index] === "\\") index++;
            if (source[index] === "\n") line++;
            index++;
        }
        return index + 1;
    };
    const skipRawString = (from: number): number | undefined => {
        // `from` is the index of the first `#` or of the quote.
        let hashes = 0;
        let index = from;
        while (source[index] === "#") {
            hashes++;
            index++;
        }
        if (source[index] !== '"') return undefined;
        const close = `"${"#".repeat(hashes)}`;
        const end = source.indexOf(close, index + 1);
        const stop = end < 0 ? length : end + close.length;
        for (let i = index; i < stop; i++) if (source[i] === "\n") line++;
        return stop;
    };
    while (at < length) {
        const char = source[at] ?? "";
        if (char === "\n") {
            line++;
            at++;
        } else if (char === " " || char === "\t" || char === "\r") at++;
        else if (char === "/" && source[at + 1] === "/") {
            const end = source.indexOf("\n", at);
            const stop = end < 0 ? length : end;
            if (source[at + 2] === "/" && source[at + 3] !== "/") out.push({ type: "doc", text: "///", line });
            at = stop;
        } else if (char === "/" && source[at + 1] === "*") {
            const outer = source[at + 2] === "*" && source[at + 3] !== "*" && source[at + 3] !== "/";
            if (outer) out.push({ type: "doc", text: "/**", line });
            let depth = 1;
            at += 2;
            while (at < length && depth > 0) {
                if (source[at] === "/" && source[at + 1] === "*") {
                    depth++;
                    at += 2;
                } else if (source[at] === "*" && source[at + 1] === "/") {
                    depth--;
                    at += 2;
                } else {
                    if (source[at] === "\n") line++;
                    at++;
                }
            }
        } else if (char === '"') {
            const start = line;
            at = skipString(at + 1);
            out.push({ type: "literal", text: '"', line: start });
        } else if (char === "'") {
            // A char literal or a lifetime.
            const next = source[at + 1] ?? "";
            const wide = next >= "\ud800" && next <= "\udbff" ? 2 : 1;
            if (next === "\\") {
                // The escaped character is read with its backslash, so that '\\' and '\'' end at their own quote.
                let index = at + 3;
                while (index < length && source[index] !== "'") index++;
                at = index + 1;
                out.push({ type: "literal", text: "'", line });
            } else if (source[at + 1 + wide] === "'") {
                at += wide + 2;
                out.push({ type: "literal", text: "'", line });
            } else {
                let index = at + 1;
                while (index < length && IDENT_PART.test(source[index] ?? "")) index++;
                out.push({ type: "lifetime", text: source.slice(at, index), line });
                at = index;
            }
        } else if (IDENT_START.test(char)) {
            let index = at + 1;
            while (index < length && IDENT_PART.test(source[index] ?? "")) index++;
            const word = source.slice(at, index);
            const start = line;
            const after = source[index];
            if ((word === "r" || word === "br" || word === "cr") && (after === '"' || after === "#")) {
                const stop = skipRawString(index);
                if (stop !== undefined) {
                    at = stop;
                    out.push({ type: "literal", text: '"', line: start });
                    continue;
                }
                // `r#name`, a raw identifier: keep the prefix, so that it is no keyword.
                let end = index + 1;
                while (end < length && IDENT_PART.test(source[end] ?? "")) end++;
                out.push({ type: "ident", text: source.slice(at, end), line });
                at = end;
            } else if ((word === "b" || word === "c") && after === '"') {
                at = skipString(index + 1);
                out.push({ type: "literal", text: '"', line: start });
            } else if (word === "b" && after === "'") {
                let end = index + 1;
                while (end < length && source[end] !== "'") end += source[end] === "\\" ? 2 : 1;
                at = end + 1;
                out.push({ type: "literal", text: "'", line });
            } else {
                out.push({ type: "ident", text: word, line });
                at = index;
            }
        } else if (char >= "0" && char <= "9") {
            let index = at + 1;
            while (index < length && /[0-9A-Za-z_]/.test(source[index] ?? "")) index++;
            if (source[index] === "." && /[0-9]/.test(source[index + 1] ?? "")) {
                index++;
                while (index < length && /[0-9A-Za-z_]/.test(source[index] ?? "")) index++;
            }
            out.push({ type: "literal", text: source.slice(at, index), line });
            at = index;
        } else {
            out.push({ type: "punct", text: char, line });
            at++;
        }
    }
    return out;
}

type Scope = "module" | "impl" | "trait" | "body";

const OPEN = new Set(["(", "[", "{"]);
const CLOSE = new Set([")", "]", "}"]);
const FN_QUALIFIERS = new Set(["fn", "unsafe", "async", "extern"]);

class Scanner {
    readonly items: Item[] = [];
    private readonly short: string[] = [];
    private readonly qualified: string[] = [];
    private at = 0;

    constructor(private readonly toks: Token[]) {}

    private text(offset = 0): string {
        const token = this.toks[this.at + offset];
        return token === undefined || token.type === "literal" || token.type === "doc" || token.type === "lifetime" ? "" : token.text;
    }

    private type(offset = 0): Token["type"] | undefined {
        return this.toks[this.at + offset]?.type;
    }

    private line(offset = 0): number {
        return (this.toks[this.at + offset] ?? this.toks[this.toks.length - 1])?.line ?? 1;
    }

    /** Skips the balanced group that opens at the cursor and returns the line of its close. */
    private skipGroup(): number {
        let depth = 0;
        let last = this.line();
        while (this.at < this.toks.length) {
            const token = this.toks[this.at++];
            if (token === undefined) break;
            last = token.line;
            if (token.type !== "punct") continue;
            if (OPEN.has(token.text)) depth++;
            else if (CLOSE.has(token.text) && --depth <= 0) break;
        }
        return last;
    }

    /**
     * Moves to the first `{` or `;` outside parentheses, brackets and generic arguments, and returns which it
     * is. A braced const argument, as in `Foo<{ N }>`, is passed over.
     */
    private header(): string {
        let angles = 0;
        while (this.at < this.toks.length) {
            const text = this.type() === "punct" ? this.text() : "";
            if (text === "(" || text === "[" || (text === "{" && angles > 0)) {
                this.skipGroup();
                continue;
            }
            if (text === "{" || text === ";") return text;
            if (text === "-" && this.type(1) === "punct" && this.text(1) === ">") this.at++;
            else if (text === "<") angles++;
            else if (text === ">" && angles > 0) angles--;
            this.at++;
        }
        return "";
    }

    /** Skips to after the `;` that ends a statement, outside every group. */
    private skipStatement(): number {
        while (this.at < this.toks.length) {
            const text = this.type() === "punct" ? this.text() : "";
            if (OPEN.has(text)) this.skipGroup();
            else if (text === ";") return this.toks[this.at++]?.line ?? 1;
            else this.at++;
        }
        return this.line(-1);
    }

    private enter(short: string, qualified: string, kind: Item["kind"], start: number): Item {
        this.short.push(short);
        this.qualified.push(qualified);
        const item: Item = { path: this.short.join("::"), qualified: this.qualified.join("::"), kind, start, end: start };
        this.items.push(item);
        return item;
    }

    private leave(item: Item, end: number): void {
        item.end = end;
        this.short.pop();
        this.qualified.pop();
    }

    /** The items of a module, an impl block or a trait, up to the `}` that closes it, which stays unread. */
    itemsOf(scope: Exclude<Scope, "body">): void {
        while (this.at < this.toks.length && !(this.type() === "punct" && this.text() === "}")) {
            if (!this.item(scope)) this.at++;
        }
    }

    /**
     * Walks an expression or a block for the items nested in it. With `statement` it starts outside a block and
     * ends after the `;` that closes the statement; without, it starts inside a block and ends after the `}`
     * that closes it. Returns the line of that last token.
     */
    private walk(statement: boolean): number {
        let braces = statement ? 0 : 1;
        let others = 0;
        let boundary = !statement;
        while (this.at < this.toks.length) {
            if (boundary && braces > 0 && this.item("body")) continue;
            const token = this.toks[this.at];
            if (token === undefined) break;
            if (token.type === "ident" && this.text(1) === "!" && this.type(1) === "punct" && OPEN.has(this.text(2)) && this.type(2) === "punct") {
                // A macro invocation: what it holds is no item of the file.
                this.at += 2;
                boundary = this.text() === "{";
                this.skipGroup();
                continue;
            }
            this.at++;
            if (token.type !== "punct") {
                boundary = false;
                continue;
            }
            if (token.text === "{") {
                braces++;
                boundary = true;
            } else if (token.text === "}") {
                braces--;
                if (braces <= 0 && !statement) return token.line;
                boundary = true;
            } else if (token.text === ";") {
                if (statement && braces === 0 && others === 0) return token.line;
                boundary = true;
            } else {
                if (token.text === "(" || token.text === "[") others++;
                else if (token.text === ")" || token.text === "]") others--;
                boundary = false;
            }
        }
        return this.line(-1);
    }

    /** Reads the item at the cursor, or what stands in an item's place and is none; `false` leaves the cursor. */
    private item(scope: Scope): boolean {
        const first = this.at;
        const start = this.line();
        const fail = (): boolean => {
            this.at = first;
            return false;
        };
        for (;;) {
            if (this.type() === "doc") this.at++;
            else if (this.type() === "punct" && this.text() === "#" && this.text(1) === "[") {
                this.at++;
                this.skipGroup();
            } else if (this.type() === "punct" && this.text() === "#" && this.text(1) === "!" && this.text(2) === "[") {
                if (this.at !== first) return fail();
                this.at += 2;
                this.skipGroup();
                return true;
            } else break;
        }
        const rooted = this.type() === "punct" && this.text() === ":" && this.text(1) === ":";
        if (this.type() !== "ident" && !rooted) return fail();
        if (this.text() === "pub") {
            this.at++;
            if (this.type() === "punct" && this.text() === "(") this.skipGroup();
        }
        for (;;) {
            const word = this.type() === "ident" ? this.text() : "";
            const next = this.type(1) === "ident" ? this.text(1) : "";
            if ((word === "default" || word === "async" || word === "unsafe" || word === "safe") && (FN_QUALIFIERS.has(next) || next === "impl" || next === "trait" || next === "mod")) this.at++;
            else if (word === "const" && FN_QUALIFIERS.has(next)) this.at++;
            else if (word === "extern") {
                const abi = this.type(1) === "literal" ? 1 : 0;
                const after = this.text(1 + abi);
                if (this.type(1 + abi) === "ident" && after === "fn") this.at += 1 + abi;
                else if (this.type(1 + abi) === "punct" && after === "{") {
                    // A foreign module: its declarations are no items of this reading.
                    this.at += 1 + abi;
                    this.skipGroup();
                    return true;
                } else if (after === "crate" && scope !== "body") {
                    this.skipStatement();
                    return true;
                } else return fail();
            } else break;
        }
        return this.keyword(scope, start) || fail();
    }

    private keyword(scope: Scope, start: number): boolean {
        const word = this.text();
        const name = this.type(1) === "ident" ? this.text(1) : "";
        const nested = scope === "impl" || scope === "trait";
        if (word === "fn" && name !== "") {
            this.at += 2;
            const opens = this.header();
            this.at++;
            if (opens === "{") {
                const item = this.enter(name, name, "fn", start);
                this.leave(item, this.walk(false));
            } else if (scope === "trait") this.leave(this.enter(name, name, "fn", start), this.line(-1));
            return true;
        }
        if ((word === "struct" || word === "enum" || word === "union") && name !== "" && !nested) {
            this.at += 2;
            const opens = this.header();
            if (opens === "") return false;
            const item = this.enter(name, name, word, start);
            this.leave(item, opens === "{" ? this.skipGroup() : (this.toks[this.at++]?.line ?? start));
            return true;
        }
        if (word === "trait" && name !== "" && !nested) {
            this.at += 2;
            if (this.header() !== "{") {
                // A trait alias.
                this.skipStatement();
                return true;
            }
            const item = this.enter(name, name, "trait", start);
            this.at++;
            this.itemsOf("trait");
            this.leave(item, this.toks[this.at++]?.line ?? this.line(-1));
            return true;
        }
        if (word === "impl" && !nested) {
            const from = ++this.at;
            if (this.header() !== "{") return false;
            const [short, qualified] = implNames(this.toks.slice(from, this.at));
            const item = this.enter(short, qualified, "impl", start);
            this.at++;
            this.itemsOf("impl");
            this.leave(item, this.toks[this.at++]?.line ?? this.line(-1));
            return true;
        }
        if (word === "mod" && name !== "" && !nested) {
            this.at += 2;
            const item = this.enter(name, name, "mod", start);
            if (this.type() === "punct" && this.text() === "{") {
                this.at++;
                this.itemsOf("module");
            }
            this.leave(item, this.toks[this.at++]?.line ?? this.line(-1));
            return true;
        }
        if (word === "const" && name !== "" && name !== "mut") {
            this.at += 2;
            const item = this.enter(name, name, "const", start);
            this.leave(item, nested ? this.skipStatement() : this.walk(true));
            return true;
        }
        if (word === "static" && name !== "" && !nested) {
            this.at += name === "mut" ? 3 : 2;
            const named = name === "mut" ? this.text(-1) : name;
            const item = this.enter(named, named, "static", start);
            this.leave(item, this.walk(true));
            return true;
        }
        if (word === "type" && name !== "") {
            this.at += 2;
            const item = this.enter(name, name, "type", start);
            this.leave(item, this.skipStatement());
            return true;
        }
        if (word === "use" && scope !== "body") {
            this.skipStatement();
            return true;
        }
        // A macro invocation in an item's place: `path!`, an optional name, and one group.
        let ahead = this.type() === "punct" && this.text() === ":" && this.text(1) === ":" ? 2 : 0;
        while (this.type(ahead) === "ident" && this.text(ahead + 1) === ":" && this.text(ahead + 2) === ":") ahead += 3;
        if (this.type(ahead) !== "ident" || this.type(ahead + 1) !== "punct" || this.text(ahead + 1) !== "!") return false;
        const invoked = this.text(ahead);
        const given = this.type(ahead + 2) === "ident" ? this.text(ahead + 2) : "";
        const group = ahead + 2 + (given === "" ? 0 : 1);
        if (this.type(group) !== "punct" || !OPEN.has(this.text(group))) return false;
        if (scope === "body" && !(invoked === "macro_rules" && given !== "")) return false;
        this.at += group;
        const braced = this.text() === "{";
        let end = this.skipGroup();
        if (!braced && this.type() === "punct" && this.text() === ";") end = this.toks[this.at++]?.line ?? end;
        if (!nested) {
            const called = given === "" ? `${invoked}!` : given;
            this.leave(this.enter(called, called, "macro", start), end);
        }
        return true;
    }
}

/** The short and the qualified name of an impl block, from the tokens between `impl` and its `{`. */
function implNames(header: Token[]): [string, string] {
    const text = (index: number) => (header[index]?.type === "punct" || header[index]?.type === "ident" ? (header[index]?.text ?? "") : "");
    let at = 0;
    const skipAngles = (): void => {
        let depth = 0;
        while (at < header.length) {
            const word = text(at);
            if (word === "-" && text(at + 1) === ">") at++;
            else if (word === "<") depth++;
            else if (word === ">" && --depth === 0) {
                at++;
                return;
            }
            at++;
        }
    };
    if (text(0) === "<") skipAngles();
    const from = at;
    let split = -1;
    let end = header.length;
    for (let depth = 0, index = from; index < header.length; index++) {
        const word = text(index);
        if (word === "-" && text(index + 1) === ">") index++;
        else if (word === "<" || word === "(" || word === "[") depth++;
        else if (word === ">" || word === ")" || word === "]") depth--;
        else if (depth === 0 && header[index]?.type === "ident" && word === "for" && text(index + 1) !== "<" && split < 0) split = index;
        else if (depth === 0 && header[index]?.type === "ident" && word === "where") {
            end = index;
            break;
        }
    }
    const last = (begin: number, stop: number, marks: string[]): string => {
        let index = begin;
        while (index < stop && (["&", "mut", ":", ...marks].includes(text(index)) || header[index]?.type === "lifetime")) index++;
        if (header[index]?.type !== "ident" || ["dyn", "impl", "fn", "unsafe", "extern"].includes(text(index))) {
            return header.slice(index, stop).map((token) => token.text).join("");
        }
        let found = "";
        for (let depth = 0; index < stop; index++) {
            const word = text(index);
            if (word === "-" && text(index + 1) === ">") index++;
            else if (word === "<" || word === "(" || word === "[") depth++;
            else if (word === ">" || word === ")" || word === "]") depth--;
            else if (depth === 0 && header[index]?.type === "ident") found = word;
        }
        return found;
    };
    if (split < 0) {
        const self = last(from, end, []);
        return [self, self];
    }
    const self = last(split + 1, end, []);
    // A negative impl and a relaxed bound are named by their trait.
    return [self, `<${self} as ${last(from, split, ["!", "?"])}>`];
}

const scanned = new Map<string, Item[]>();

/** The named items of a Rust source with their lines, nested items included. The last few sources are kept. */
export function rustItems(source: string): Item[] {
    let items = scanned.get(source);
    if (items === undefined) {
        const scanner = new Scanner(tokens(source));
        scanner.itemsOf("module");
        items = scanner.items;
        if (scanned.size >= 64) scanned.delete(scanned.keys().next().value ?? "");
        scanned.set(source, items);
    }
    return items;
}

export interface SymbolAnchor {
    /** The document line that holds the anchor. */
    line: number;
    text: string;
    /** The Rust file as written, by the rule of a bare line anchor's path. */
    path: string;
    name: string;
    /** The lines of the item the anchor names, its first line being 1; absent for the whole item. */
    first?: number;
    last?: number;
}

const SYMBOL = /(?<![\w/.-])((?:[\w.-]+\/)*[\w.-]+\.rs)::((?:[\w@]+::)*(?:impl-)?[\w@]+!?)(?::(\d+)(?:-(\d+))?)?(?![\w!@-]|\.\d|::|:\d)/g;

export function findSymbolAnchors(text: string): SymbolAnchor[] {
    const anchors: SymbolAnchor[] = [];
    text.split("\n").forEach((content, index) => {
        for (const match of content.matchAll(SYMBOL)) {
            const first = match[3] === undefined ? undefined : Number(match[3]);
            const last = first === undefined ? undefined : Number(match[4] ?? match[3]);
            anchors.push({ line: index + 1, text: match[0], path: match[1] ?? "", name: match[2] ?? "", first, last });
        }
    });
    return anchors;
}

function written(path: string, kind: Item["kind"]): string {
    const at = path.replace(/<(\w+) as (\w+)>/g, "$1@$2");
    if (kind !== "impl") return at;
    const cut = at.lastIndexOf("::");
    return cut < 0 ? `impl-${at}` : `${at.slice(0, cut + 2)}impl-${at.slice(cut + 2)}`;
}

/** The items `name` names among `items`: by the short name, or by the name that states a block's trait. */
export function namedItems(items: Item[], name: string): Item[] {
    return items.filter((item) => written(item.path, item.kind) === name || written(item.qualified, item.kind) === name);
}

/** A name that names `item` alone among `items`: the short one where it does, else the one with the trait. */
export function nameOf(items: Item[], item: Item): string | undefined {
    for (const name of [written(item.path, item.kind), written(item.qualified, item.kind)]) {
        const named = namedItems(items, name);
        if (named.length === 1 && named[0] === item && /^(?:[\w@]+::)*(?:impl-)?[\w@]+!?$/.test(name)) return name;
    }
    return undefined;
}

/** The innermost item that holds the lines `start..end`. */
export function enclosing(items: Item[], start: number, end: number): Item | undefined {
    let best: Item | undefined;
    for (const item of items) {
        if (item.start > start || end > item.end) continue;
        if (best === undefined || item.end - item.start < best.end - best.start || (item.end - item.start === best.end - best.start && item.start >= best.start)) best = item;
    }
    return best;
}

export type Resolved = { start: number; end: number; item: Item } | { error: string };

/** The lines of a file that an anchor names, given the file's items. */
export function resolveSymbol(items: Item[], anchor: Pick<SymbolAnchor, "name" | "first" | "last">): Resolved {
    const named = namedItems(items, anchor.name);
    if (named.length !== 1) return { error: named.length === 0 ? "names no item" : `names ${named.length} items` };
    const item = named[0] as Item;
    if (anchor.first === undefined) return { start: item.start, end: item.end, item };
    const start = item.start + anchor.first - 1;
    const end = item.start + (anchor.last ?? anchor.first) - 1;
    if (anchor.first < 1 || end < start) return { error: "cites an empty or reversed range" };
    if (end > item.end) return { error: `cites past the end of ${anchor.name} (${item.end - item.start + 1} lines)` };
    return { start, end, item };
}

export type Converted = { anchor: string } | { kept: string };

/**
 * The symbol anchor for a line anchor `start..end` that was written against `then`, valid at `head`: the item
 * is named as it stood then, and the lines are those the cited lines stand at now, which `hunks` (then to
 * head) give. A range whose lines were edited since is kept for a person's read.
 */
export function convertAsWritten(then: string, head: string, hunks: Hunk[], path: string, start: number, end: number): Converted {
    const thenItems = rustItems(then);
    const item = enclosing(thenItems, start, end);
    const name = item === undefined ? undefined : nameOf(thenItems, item);
    if (item === undefined || name === undefined) return { kept: "unnamed" };
    const headItems = rustItems(head);
    const now = namedItems(headItems, name);
    if (now.length !== 1 || nameOf(headItems, now[0] as Item) === undefined) return { kept: "name lost" };
    const mapped = mapRange(hunks, start, end);
    if (mapped.kind === "changed") return { kept: "lines edited" };
    const [first, last] = mapped.kind === "moved" ? [mapped.start, mapped.end] : [start, end];
    const target = now[0] as Item;
    if (first < target.start || last > target.end) return { kept: "lines left the item" };
    const whole = first === target.start && last === target.end;
    return { anchor: `${path}::${name}${whole ? "" : `:${first - target.start + 1}${last > first ? `-${last - target.start + 1}` : ""}`}` };
}

function bareMatches(paths: Set<string>, path: string): string[] {
    if (paths.has(path)) return [path];
    const suffix = `/${path}`;
    return [...paths].filter((candidate) => candidate.endsWith(suffix));
}

/**
 * The file and the lines a symbol anchor names among `paths`. The path is read as a bare line anchor's is,
 * except that a path several files end with names the one file among them that holds the item.
 */
export function locateSymbol(paths: Set<string>, items: (path: string) => Item[], anchor: SymbolAnchor): ({ file: string } & Exclude<Resolved, { error: string }>) | { error: string } {
    const files = bareMatches(paths, anchor.path);
    if (files.length === 0) return { error: "cites no tracked file" };
    const found = files.map((file) => ({ file, resolved: resolveSymbol(items(file), anchor) }));
    const hits = found.filter((entry) => !("error" in entry.resolved));
    if (hits.length === 1) {
        const hit = hits[0] as (typeof found)[number];
        return { file: hit.file, ...(hit.resolved as Exclude<Resolved, { error: string }>) };
    }
    if (files.length === 1) return { error: `${(found[0]?.resolved as { error: string }).error} in ${files[0]}` };
    return { error: hits.length === 0 ? `names an item of none of the ${files.length} files of that name` : `names an item in ${hits.length} files of that name` };
}

/**
 * Two rules for the symbol anchors of tracked Markdown. Every anchor names one item at HEAD and lines inside
 * it: this needs no base, so it holds for a document the change leaves alone. And an anchor of a line the
 * change leaves alone still names the lines it named at the base: lines the change edits are reported as the
 * line check reports them, and lines that moved inside their item are reported with where they stand.
 */
export function checkSymbolAnchors(repo: Repository): Report {
    const report: Report = { findings: [], notices: [] };
    const headItems = new Map<string, Item[]>();
    const items = (path: string): Item[] => {
        let list = headItems.get(path);
        if (list === undefined) headItems.set(path, (list = rustItems(repo.text(path))));
        return list;
    };
    for (const doc of [...repo.tracked].filter((path) => path.endsWith(".md")).sort()) {
        const anchors = findSymbolAnchors(repo.text(doc));
        if (anchors.length === 0) continue;
        const docChange = repo.changes.get(doc);
        const written = new Set<number>();
        if (docChange?.kind === "modified") {
            for (const hunk of repo.hunks(docChange.base, doc)) for (let offset = 0; offset < hunk.newCount; offset++) written.add(hunk.newStart + offset);
        }
        const entries: Entry[] = docChange === undefined ? report.notices : report.findings;
        for (const anchor of anchors) {
            const located = locateSymbol(repo.tracked, items, anchor);
            if ("error" in located) {
                report.findings.push({ doc, line: anchor.line, message: `${anchor.text} ${located.error}` });
                continue;
            }
            const change = repo.changes.get(located.file);
            if (change?.kind !== "modified" || docChange?.kind === "added" || written.has(anchor.line)) continue;
            const base = resolveSymbol(rustItems(repo.baseText(change.base)), anchor);
            if ("error" in base) continue;
            const mapped = mapRange(repo.hunks(change.base, located.file), base.start, base.end);
            if (mapped.kind === "changed") {
                // An anchor of a whole item names the item, and an edit inside it is what the name allows.
                if (anchor.first !== undefined) entries.push({ doc, line: anchor.line, message: `${anchor.text} cites lines this change edits` });
                continue;
            }
            const [start, end] = mapped.kind === "moved" ? [mapped.start, mapped.end] : [base.start, base.end];
            if (start === located.start && end === located.end) continue;
            const first = start - located.item.start + 1;
            const range = `${first}${end > start ? `-${end - located.item.start + 1}` : ""}`;
            entries.push({ doc, line: anchor.line, message: `${anchor.text} cites lines that moved to ${anchor.path}::${anchor.name}:${range}` });
        }
    }
    return report;
}

export interface Sources {
    /** The file at HEAD. */
    head(path: string): string;
    /** The file as it stood when the document line `line` was last written, where it stood at that path. */
    then(line: number, path: string): string | undefined;
    /** The hunks from that state of the file to HEAD. */
    hunks(line: number, path: string): Hunk[];
}

/**
 * A document with each line anchor into a Rust file written as a symbol anchor, where one stands for it: the
 * anchor is read against the file as it stood when its document line was last written, so an anchor whose
 * lines have moved since is converted to where its lines stand. A list of ranges behind one path, and a
 * backticked range that takes its path from the anchor before it, convert as a whole or not at all; a link
 * stays a link. `counts` says what was converted and why the rest was kept.
 */
export function convertDocument(doc: string, text: string, tracked: Set<string>, sources: Sources): { text: string; counts: Record<string, number> } {
    const lines = text.split("\n");
    const counts: Record<string, number> = {};
    const count = (key: string, by = 1) => {
        counts[key] = (counts[key] ?? 0) + by;
    };
    const anchors = findAnchors(text);
    const escaped = (literal: string) => literal.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    for (let index = 0; index < anchors.length; ) {
        const anchor = anchors[index] as (typeof anchors)[number];
        const target = resolveAnchor(tracked, doc, anchor);
        if (target === undefined || !target.endsWith(".rs") || anchor.form !== "bare") {
            count(target === undefined ? "kept: names no one tracked file" : anchor.form !== "bare" ? "kept: a link" : "kept: no Rust file");
            index++;
            continue;
        }
        let run = index + 1;
        while (run < anchors.length && anchors[run]?.line === anchor.line && anchors[run]?.path === anchor.path && anchors[run]?.form === "bare") run++;
        // The longest list of ranges from this anchor on that the line holds as one written citation.
        const content = lines[anchor.line - 1] ?? "";
        let unit: { stop: number; literal: RegExp; ticked: boolean } | undefined;
        for (let stop = run; stop > index && unit === undefined; stop--) {
            const ranges = anchors.slice(index, stop).map((entry) => entry.text.slice(entry.text.lastIndexOf(":") + 1)).join(",");
            const spelled = new RegExp(`(?<![\\w/.-])${escaped(`${anchor.path}:${ranges}`)}(?![\\w,-]|\\.\\d)`);
            const ticked = new RegExp(escaped(`\`:${ranges}\``));
            if (spelled.test(content)) unit = { stop, literal: spelled, ticked: false };
            else if (ticked.test(content)) unit = { stop, literal: ticked, ticked: true };
        }
        if (unit === undefined) {
            count("kept: written in a form the rewrite does not read");
            index++;
            continue;
        }
        const pieces = anchors.slice(index, unit.stop).map((entry): Converted => {
            const then = sources.then(entry.line, target);
            if (then === undefined) return { kept: "the file was not at this path when the line was written" };
            return convertAsWritten(then, sources.head(target), sources.hunks(entry.line, target), entry.path, entry.start, entry.end);
        });
        if (pieces.every((piece) => "anchor" in piece)) {
            const joined = pieces.map((piece) => ("anchor" in piece ? piece.anchor : "")).join(", ");
            lines[anchor.line - 1] = content.replace(unit.literal, () => (unit?.ticked ? `\`${joined}\`` : joined));
            count("converted", pieces.length);
        } else {
            for (const piece of pieces) count("kept" in piece ? `kept: ${piece.kept}` : "kept: beside a range of its list that was kept");
        }
        index = unit.stop;
    }
    return { text: lines.join("\n"), counts };
}

function git(args: string[]): { status: number; text: string } {
    const result = Bun.spawnSync(["git", ...args], { stdout: "pipe", stderr: "pipe" });
    return { status: result.exitCode, text: result.stdout.toString() };
}

function must(args: string[]): string {
    const result = git(args);
    if (result.status !== 0) throw new Error(`git ${args.join(" ")} exited ${result.status}`);
    return result.text;
}

function gitSources(doc: string): Sources {
    const written = new Map<number, string>();
    for (const match of must(["blame", "-p", "HEAD", "--", doc]).matchAll(/^([0-9a-f]{40}) \d+ (\d+)(?: \d+)?$/gm)) written.set(Number(match[2]), match[1] ?? "");
    const texts = new Map<string, string | undefined>();
    const show = (revision: string, path: string): string | undefined => {
        const key = `${revision}:${path}`;
        if (!texts.has(key)) {
            const shown = git(["show", key]);
            texts.set(key, shown.status === 0 ? shown.text : undefined);
        }
        return texts.get(key);
    };
    const diffs = new Map<string, Hunk[]>();
    return {
        head: (path) => show("HEAD", path) ?? "",
        then: (line, path) => show(written.get(line) ?? "HEAD", path),
        hunks: (line, path) => {
            const key = `${written.get(line) ?? "HEAD"}:${path}`;
            let hunks = diffs.get(key);
            if (hunks === undefined) diffs.set(key, (hunks = parseHunks(git(["diff", "-U0", "--no-color", "--no-ext-diff", key, `HEAD:${path}`]).text)));
            return hunks;
        },
    };
}

if (import.meta.main) {
    const [command, ...rest] = process.argv.slice(2);
    if (command === "check") {
        const report = checkSymbolAnchors(gitRepository(rest[0] ?? "HEAD"));
        for (const notice of report.notices) console.log(`::notice file=${notice.doc},line=${notice.line}::${notice.message}`);
        for (const finding of report.findings) console.log(`::error file=${finding.doc},line=${finding.line}::${finding.message}`);
        if (report.findings.length > 0) process.exit(1);
        console.log(`doc symbol anchors: every anchor names one item (${report.notices.length} notices)`);
    } else if (command === "convert") {
        const write = rest[0] === "--write";
        const tracked = new Set(must(["ls-tree", "-r", "-z", "--name-only", "HEAD"]).split("\0").filter(Boolean));
        const total: Record<string, number> = {};
        for (const doc of write ? rest.slice(1) : rest) {
            const { text, counts } = convertDocument(doc, must(["show", `HEAD:${doc}`]), tracked, gitSources(doc));
            for (const [key, value] of Object.entries(counts)) total[key] = (total[key] ?? 0) + value;
            if (write && (counts.converted ?? 0) > 0) await Bun.write(doc, text);
        }
        for (const [key, value] of Object.entries(total).sort()) console.log(`${String(value).padStart(7)}  ${key}`);
    } else if (command === "resolve" && rest[0] !== undefined) {
        const anchor = findSymbolAnchors(rest[0])[0];
        const tracked = new Set(must(["ls-tree", "-r", "-z", "--name-only", "HEAD"]).split("\0").filter(Boolean));
        const located = anchor === undefined ? { error: "is no symbol anchor" } : locateSymbol(tracked, (path) => rustItems(must(["show", `HEAD:${path}`])), anchor);
        if ("error" in located) {
            console.error(`${rest[0]} ${located.error}`);
            process.exit(1);
        }
        console.log(`${located.file}:${located.start}-${located.end}`);
    } else {
        console.error("usage: bun scripts/doc-symbol-anchors.ts check [<base-ref>] | convert [--write] <doc.md>... | resolve <anchor>");
        process.exit(2);
    }
}
