// json.ts: a JSON reader that keeps what JSON.parse loses and the contract weighs:
// a member that appears twice, a \u escape of a surrogate outside a pair, and how a number was written.
// Written from docs/portable-contract.md at contract-release-1 ("JSON form", "Evolution").

export type JNode =
  | { t: "null" }
  | { t: "bool"; v: boolean }
  | { t: "num"; raw: string }
  | { t: "str"; v: string; text: boolean } // text is false where an escape named a surrogate outside a pair
  | { t: "arr"; items: JNode[] }
  | { t: "obj"; members: JMember[] };
export type JMember = { name: string; nameText: boolean; value: JNode };

class Reader {
  i = 0;
  constructor(readonly s: string) {}
  ws() {
    for (;;) {
      const c = this.s.charCodeAt(this.i);
      if (c === 0x20 || c === 0x09 || c === 0x0a || c === 0x0d) this.i++;
      else return;
    }
  }
  fail(): never {
    throw new SyntaxError("no JSON");
  }
  value(): JNode {
    this.ws();
    const c = this.s[this.i];
    if (c === "{") return this.object();
    if (c === "[") return this.array();
    if (c === '"') {
      const [v, text] = this.string();
      return { t: "str", v, text };
    }
    if (c === "t") return this.word("true", { t: "bool", v: true });
    if (c === "f") return this.word("false", { t: "bool", v: false });
    if (c === "n") return this.word("null", { t: "null" });
    return this.number();
  }
  word(w: string, node: JNode): JNode {
    if (this.s.startsWith(w, this.i)) {
      this.i += w.length;
      return node;
    }
    this.fail();
  }
  number(): JNode {
    const m = /^-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/.exec(this.s.slice(this.i, this.i + 400));
    if (!m) this.fail();
    let raw = m[0];
    if (raw.length === 400) {
      // a very long number: read on to its end
      const rest = /^[0-9]*/.exec(this.s.slice(this.i + 400))![0];
      raw += rest;
    }
    this.i += raw.length;
    return { t: "num", raw };
  }
  string(): [string, boolean] {
    this.i++; // the opening quote
    let out = "";
    let text = true;
    for (;;) {
      const c = this.s.charCodeAt(this.i);
      if (Number.isNaN(c) || c < 0x20) this.fail();
      if (c === 0x22) {
        this.i++;
        return [out, text];
      }
      if (c !== 0x5c) {
        out += this.s[this.i++];
        continue;
      }
      const e = this.s[this.i + 1];
      this.i += 2;
      if (e === "u") {
        const u = this.hex4();
        if (u >= 0xd800 && u <= 0xdbff) {
          if (this.s[this.i] === "\\" && this.s[this.i + 1] === "u") {
            const save = this.i;
            this.i += 2;
            const lo = this.hex4();
            if (lo >= 0xdc00 && lo <= 0xdfff) {
              out += String.fromCharCode(u, lo);
              continue;
            }
            this.i = save; // the second escape is read on its own
          }
          text = false;
          out += "\ufffd";
        } else if (u >= 0xdc00 && u <= 0xdfff) {
          text = false;
          out += "\ufffd";
        } else out += String.fromCharCode(u);
        continue;
      }
      const plain = { '"': '"', "\\": "\\", "/": "/", b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" }[e as string];
      if (plain === undefined) this.fail();
      out += plain;
    }
  }
  hex4(): number {
    const h = this.s.slice(this.i, this.i + 4);
    if (!/^[0-9a-fA-F]{4}$/.test(h)) this.fail();
    this.i += 4;
    return parseInt(h, 16);
  }
  array(): JNode {
    this.i++;
    const items: JNode[] = [];
    this.ws();
    if (this.s[this.i] === "]") {
      this.i++;
      return { t: "arr", items };
    }
    for (;;) {
      items.push(this.value());
      this.ws();
      const c = this.s[this.i++];
      if (c === "]") return { t: "arr", items };
      if (c !== ",") this.fail();
    }
  }
  object(): JNode {
    this.i++;
    const members: JMember[] = [];
    this.ws();
    if (this.s[this.i] === "}") {
      this.i++;
      return { t: "obj", members };
    }
    for (;;) {
      this.ws();
      if (this.s[this.i] !== '"') this.fail();
      const [name, nameText] = this.string();
      this.ws();
      if (this.s[this.i++] !== ":") this.fail();
      members.push({ name, nameText, value: this.value() });
      this.ws();
      const c = this.s[this.i++];
      if (c === "}") return { t: "obj", members };
      if (c !== ",") this.fail();
    }
  }
}

/** One JSON value on a line, or undefined where the line is no JSON (or nests deeper than this reader's stack). */
export function parseLine(s: string): JNode | undefined {
  try {
    const r = new Reader(s);
    const v = r.value();
    r.ws();
    return r.i === s.length ? v : undefined;
  } catch (e) {
    if (e instanceof SyntaxError || e instanceof RangeError) return undefined;
    throw e;
  }
}

/** The UTF-8 bytes of a decoded string: every bound of the contract counts these. */
export function bytes(s: string): number {
  return Buffer.byteLength(s, "utf8");
}

/** A whole number written with digits alone, as a BigInt; undefined for 1.0, 1e1, -0 and every other form. */
export function digits(n: JNode): bigint | undefined {
  if (n.t !== "num" || !/^(0|[1-9][0-9]*)$/.test(n.raw)) return undefined;
  return BigInt(n.raw);
}

/** Every member of `o` named `name`. */
export function all(o: JMember[], name: string): JNode[] {
  return o.filter((m) => m.name === name).map((m) => m.value);
}

/** True where a member name is no text, or one name stands twice, at any depth: what fails a request's shape. */
export function twiceOrNoText(n: JNode): boolean {
  if (n.t === "str") return !n.text;
  if (n.t === "arr") return n.items.some(twiceOrNoText);
  if (n.t !== "obj") return false;
  const seen = new Set<string>();
  for (const m of n.members) {
    if (!m.nameText || seen.has(m.name) || twiceOrNoText(m.value)) return true;
    seen.add(m.name);
  }
  return false;
}

/** Splits a byte stream into lines under the contract's bound of 16,777,215 bytes ahead of the line feed. */
export class Lines {
  static readonly MAX = 16_777_215;
  private parts: Uint8Array[] = [];
  private held = 0;
  private over = false;
  /** Calls `line` for each whole line of `chunk`; `undefined` stands for a line over the bound. */
  push(chunk: Uint8Array, line: (l: Uint8Array | undefined) => void) {
    let from = 0;
    for (;;) {
      const lf = chunk.indexOf(0x0a, from);
      const piece = chunk.subarray(from, lf < 0 ? chunk.length : lf);
      if (!this.over) {
        if (this.held + piece.length > Lines.MAX) {
          this.over = true;
          this.parts = [];
        } else {
          this.parts.push(lf < 0 ? piece.slice() : piece);
          this.held += piece.length;
        }
      }
      if (lf < 0) return;
      line(this.over ? undefined : Buffer.concat(this.parts));
      this.parts = [];
      this.held = 0;
      this.over = false;
      from = lf + 1;
    }
  }
  /** The last line with no line feed, where the stream held one. */
  end(line: (l: Uint8Array | undefined) => void) {
    if (this.over) line(undefined);
    else if (this.held > 0) line(Buffer.concat(this.parts));
    this.parts = [];
    this.held = 0;
    this.over = false;
  }
}

/** The line's text where it is UTF-8. */
export function utf8(l: Uint8Array): string | undefined {
  try {
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(l);
  } catch {
    return undefined;
  }
}
