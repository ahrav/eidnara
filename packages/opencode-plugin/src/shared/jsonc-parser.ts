import { closeSync, constants, existsSync, fstatSync, openSync, readFileSync } from "node:fs";

import {
    createScanner,
    getNodeValue,
    type Node,
    type ParseError,
    parseTree,
    visit,
} from "jsonc-parser";
import { isRecord } from "./record-type-guard";

const PROTOTYPE_POLLUTION_KEYS = new Set(["__proto__", "constructor", "prototype"]);

export function isPrototypePollutionKey(key: string): boolean {
    return PROTOTYPE_POLLUTION_KEYS.has(key);
}

/**
 * comment-json boxes a scalar root (`"x"` parses to a `String` object), which `isRecord` cannot tell from an object root.
 * Only a plain-prototype object counts as an object root.
 */
export function isCommentJsonObjectRoot(value: unknown): value is Record<string, unknown> {
    return isRecord(value) && Object.getPrototypeOf(value) === Object.prototype;
}

/**
 * `true` when the text holds no JSON value: empty, whitespace, or comments only.
 * Writers use this to seed an initial object while keeping the existing comments.
 * Missing input surfaces as a zero-length error at end of text; an unexpected
 * token has a non-zero length and makes the text malformed rather than empty.
 */
export function isJsoncEmpty(content: string): boolean {
    const text = content.charCodeAt(0) === 0xfeff ? content.slice(1) : content;
    let empty = true;
    const sawValue = (): void => {
        empty = false;
    };
    visit(text, {
        onObjectBegin: sawValue,
        onArrayBegin: sawValue,
        onLiteralValue: sawValue,
        onError: (_code, _offset, length) => {
            if (length > 0) empty = false;
        },
    });
    return empty;
}

export interface ParsedJsonSanitizerOptions {
    onRejectedKey?: (path: readonly (string | number)[]) => void;
}

/**
 * sanitizeParsedJson copies parsed JSON into fresh own-property-only containers while rejecting keys that can alter an object's prototype during a later merge.
 */
export function sanitizeParsedJson<T>(
    value: T,
    options: ParsedJsonSanitizerOptions = {},
    path: readonly (string | number)[] = [],
): T {
    if (Array.isArray(value)) {
        return value.map((entry, index) =>
            sanitizeParsedJson(entry, options, [...path, index]),
        ) as T;
    }
    if (value === null || typeof value !== "object") return value;
    // `comment-json` boxes a scalar top level as `Number`, `String`, or `Boolean`; the boxed prototype is not a prototype override.
    if (value instanceof Number || value instanceof String || value instanceof Boolean) {
        return value.valueOf() as T;
    }

    const source = value as Record<string, unknown>;
    const sourcePrototype = Object.getPrototypeOf(source);
    // Any non-plain prototype (a parser-injected object OR null) is treated
    // as an attempted __proto__ override; the rebuilt object always gets a
    // plain prototype either way.
    if (sourcePrototype !== Object.prototype) {
        options.onRejectedKey?.([...path, "__proto__"]);
    }

    const sanitized: Record<string, unknown> = {};
    for (const key of Object.keys(source)) {
        if (isPrototypePollutionKey(key)) {
            options.onRejectedKey?.([...path, key]);
            continue;
        }
        Object.defineProperty(sanitized, key, {
            value: sanitizeParsedJson(source[key], options, [...path, key]),
            enumerable: true,
            configurable: true,
            writable: true,
        });
    }
    return sanitized as T;
}

/** Matches a high surrogate without a following low surrogate, or a low surrogate without a preceding high one. */
const LONE_SURROGATE = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/;

/**
 * `jsonc-parser` accepts two scalar shapes that `serde_json`, which reads the
 * same file in the daemon, rejects: an out-of-range literal such as `1e400`
 * (read as `Infinity`) and a string with an unpaired UTF-16 surrogate escape
 * such as `"\ud800"`.
 */
function assertScalarsWellFormed(node: Node): void {
    if (node.type === "number" && !Number.isFinite(node.value)) {
        throw new SyntaxError("Invalid JSONC");
    }
    if (node.type === "string" && LONE_SURROGATE.test(node.value)) {
        throw new SyntaxError("Invalid JSONC");
    }
    for (const child of node.children ?? []) {
        assertScalarsWellFormed(child);
    }
}

/**
 * Isolated modules cannot reference jsonc-parser's const-enum SyntaxKind.
 * These are the `SyntaxKind` values for the closing brackets, the comma, the first and the last of the
 * literals (`null`, `true`, `false`, a string, a number), the comment trivia and end of file.
 */
const TOKEN_CLOSE_BRACE = 2;
const TOKEN_CLOSE_BRACKET = 4;
const TOKEN_COMMA = 5;
const TOKEN_FIRST_LITERAL = 7;
const TOKEN_LAST_LITERAL = 11;
const TOKEN_LINE_COMMENT = 12;
const TOKEN_BLOCK_COMMENT = 13;
const TOKEN_EOF = 17;

/**
 * Removes JSONC comments with the package scanner, preserving comment markers inside strings.
 * Replaces a block comment with a space to prevent `1/*c*&#47;2` becoming `12`. One that nothing closes is no JSONC, as for
 * the daemon, and what stands behind it can be a setting.
 */
export function stripJsoncComments(content: string): string {
    const scanner = createScanner(content, false);
    let result = "";
    for (;;) {
        const kind = scanner.scan();
        if (kind === TOKEN_EOF) return result;
        if (kind === TOKEN_LINE_COMMENT) continue;
        if (kind === TOKEN_BLOCK_COMMENT) {
            // The `ScanError` of a comment that nothing closes.
            if (scanner.getTokenError() === 1) throw new SyntaxError("Invalid JSONC");
            result += " ";
            continue;
        }
        result += content.slice(
            scanner.getTokenOffset(),
            scanner.getTokenOffset() + scanner.getTokenLength(),
        );
    }
}

/**
 * `text` with a space in place of each comma that only comments and white space part from a closing bracket.
 * comment-json keeps one list of comments behind the last value of an object or an array: where a comma
 * follows that value, the comment on the comma's line is lost to the lines below it. The text keeps its
 * length, so each offset and each line stays where it was. A comma behind no value, as in `{,}`, stays, so
 * that a syntax error names its place.
 *
 * A text that holds U+2028 or U+2029 is returned as it is, and can still lose such a comment: comment-json
 * ends a line comment at these two and this scanner does not, so a comma that is the last one here can part
 * two values there.
 */
export function blankTrailingCommas(text: string): string {
    if (/[\u2028\u2029]/.test(text)) return text;
    const scanner = createScanner(text, true);
    let result = "";
    let copied = 0;
    let comma: number | undefined;
    let behindValue = false;
    for (;;) {
        const kind = scanner.scan();
        if (kind === TOKEN_EOF) return result + text.slice(copied);
        const closes = kind === TOKEN_CLOSE_BRACE || kind === TOKEN_CLOSE_BRACKET;
        if (closes && comma !== undefined) {
            result += `${text.slice(copied, comma)} `;
            copied = comma + 1;
        }
        comma = kind === TOKEN_COMMA && behindValue ? scanner.getTokenOffset() : undefined;
        behindValue = closes || (kind >= TOKEN_FIRST_LITERAL && kind <= TOKEN_LAST_LITERAL);
    }
}

/** Allows trailing commas and removes a leading byte-order mark before parsing. */
export function parseJsoncTree(content: string): Node {
    const text = content.charCodeAt(0) === 0xfeff ? content.slice(1) : content;
    const errors: ParseError[] = [];
    const root = parseTree(text, errors, { allowTrailingComma: true });
    if (!root || errors.length > 0) {
        throw new SyntaxError("Invalid JSONC");
    }
    assertScalarsWellFormed(root);
    return root;
}

/**
 * Builds values the way `JSON.parse` does: objects have `Object.prototype`,
 * `__proto__` is an own property, and the last duplicate key wins.
 * `getNodeValue` returns null-prototype objects instead.
 */
function nodeToJsonValue(node: Node): unknown {
    switch (node.type) {
        case "array":
            return (node.children ?? []).map(nodeToJsonValue);
        case "object": {
            const object: Record<string, unknown> = {};
            for (const property of node.children ?? []) {
                const [keyNode, valueNode] = property.children ?? [];
                if (!keyNode || !valueNode || typeof keyNode.value !== "string") continue;
                Object.defineProperty(object, keyNode.value, {
                    value: nodeToJsonValue(valueNode),
                    enumerable: true,
                    configurable: true,
                    writable: true,
                });
            }
            return object;
        }
        default:
            return getNodeValue(node);
    }
}

/**
 * The path of each key that an object of `node` holds more than once, one path for each. The last of them is the value
 * that {@link parseConfigJsonc} gives and that the daemon reads, whole, and the others are lost. Below the eighth level,
 * where no setting stands, none is looked for: each step down copies the path, and a file can nest to any depth.
 */
export function repeatedKeyPaths(
    node: Node,
    path: readonly (string | number)[] = [],
): (string | number)[][] {
    if (path.length >= 8) return [];
    if (node.type === "array")
        return (node.children ?? []).flatMap((child, index) =>
            repeatedKeyPaths(child, [...path, index]),
        );
    if (node.type !== "object") return [];
    const last = new Map<string, Node>();
    const repeated = new Set<string>();
    for (const { children: [key, value] = [] } of node.children ?? []) {
        if (!value || typeof key?.value !== "string") continue;
        if (last.has(key.value)) repeated.add(key.value);
        last.set(key.value, value);
    }
    return [
        ...[...repeated].map((key) => [...path, key]),
        ...[...last].flatMap(([key, value]) => repeatedKeyPaths(value, [...path, key])),
    ];
}

/** Sanitizes parsed JSONC to reject prototype-pollution keys. */
export function parseConfigJsonc<T = unknown>(
    content: string,
    options: ParsedJsonSanitizerOptions = {},
): T {
    return sanitizeParsedJson(nodeToJsonValue(parseJsoncTree(content)) as T, options);
}

/**
 * A FIFO without a writer blocks a blocking read-only open; `O_NONBLOCK` lets the function
 * reject it after `fstat`. A fatal decoder rejects malformed UTF-8 instead of substituting U+FFFD.
 * `ignoreBOM` keeps a leading U+FEFF in the returned string; the parsers below strip it themselves.
 */
export function readJsoncBytes(filePath: string): string {
    const { O_RDONLY, O_NONBLOCK } = constants;
    const fd = openSync(filePath, O_RDONLY | (O_NONBLOCK ?? 0));
    try {
        if (!fstatSync(fd).isFile()) {
            throw new Error(`not a regular file: ${filePath}`);
        }
        return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(readFileSync(fd));
    } finally {
        closeSync(fd);
    }
}

/** Returns `null` for a missing, unreadable, or non-regular file and for malformed JSONC. */
export function readJsoncFile<T = unknown>(
    filePath: string,
    options: ParsedJsonSanitizerOptions = {},
): T | null {
    try {
        return parseConfigJsonc<T>(readJsoncBytes(filePath), options);
    } catch (_error) {
        return null;
    }
}

export function detectConfigFile(basePath: string): {
    format: "json" | "jsonc" | "none";
    path: string;
} {
    const jsoncPath = `${basePath}.jsonc`;
    const jsonPath = `${basePath}.json`;

    if (existsSync(jsoncPath)) {
        return { format: "jsonc", path: jsoncPath };
    }

    if (existsSync(jsonPath)) {
        return { format: "json", path: jsonPath };
    }

    return { format: "none", path: jsoncPath };
}
