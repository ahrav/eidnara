// A JSON reader that keeps what JSON.parse loses and the contract weighs: a member that appears twice,
// a number's own spelling, and a `\u` escape of a surrogate outside a pair ("no text").
// Written from docs/portable-contract.md, sections "JSON form" and "Evolution".
export type Member = { k: string; kbad: boolean; v: J };
export type J =
  | { t: "obj"; m: Member[] }
  | { t: "arr"; a: J[] }
  | { t: "str"; s: string; bad: boolean }
  | { t: "num"; raw: string }
  | { t: "bool"; b: boolean }
  | { t: "null" };

export function parse(text: string): J | undefined {
  let i = 0;
  const ws = () => { while (i < text.length && " \t\n\r".includes(text[i]!)) i++; };
  const fail = (): never => { throw new Error("no JSON"); };
  function str(): { s: string; bad: boolean } {
    let s = "", bad = false;
    i++; // the opening quote
    for (;;) {
      if (i >= text.length) fail();
      const c = text[i]!;
      if (c === '"') { i++; break; }
      if (c < " ") fail();
      if (c !== "\\") { s += c; i++; continue; }
      const e = text[i + 1];
      i += 2;
      if (e === "u") {
        const hex = text.slice(i, i + 4);
        if (!/^[0-9a-fA-F]{4}$/.test(hex)) fail();
        i += 4;
        s += String.fromCharCode(parseInt(hex, 16));
      } else {
        const at = '"\\/bfnrt'.indexOf(e ?? "?");
        if (at < 0) fail();
        s += '"\\/\b\f\n\r\t'[at];
      }
    }
    // A surrogate that stands outside a pair makes the string "no text".
    for (let n = 0; n < s.length; n++) {
      const u = s.charCodeAt(n);
      if (u >= 0xd800 && u <= 0xdbff) {
        const next = s.charCodeAt(n + 1);
        if (next >= 0xdc00 && next <= 0xdfff) n++; else bad = true;
      } else if (u >= 0xdc00 && u <= 0xdfff) bad = true;
    }
    return { s, bad };
  }
  function value(depth: number): J {
    if (depth > 512) fail();
    ws();
    const c = text[i];
    if (c === "{") {
      i++;
      const m: Member[] = [];
      ws();
      if (text[i] === "}") { i++; return { t: "obj", m }; }
      for (;;) {
        ws();
        if (text[i] !== '"') fail();
        const k = str();
        ws();
        if (text[i] !== ":") fail();
        i++;
        m.push({ k: k.s, kbad: k.bad, v: value(depth + 1) });
        ws();
        if (text[i] === ",") { i++; continue; }
        if (text[i] === "}") { i++; return { t: "obj", m }; }
        fail();
      }
    }
    if (c === "[") {
      i++;
      const a: J[] = [];
      ws();
      if (text[i] === "]") { i++; return { t: "arr", a }; }
      for (;;) {
        a.push(value(depth + 1));
        ws();
        if (text[i] === ",") { i++; continue; }
        if (text[i] === "]") { i++; return { t: "arr", a }; }
        fail();
      }
    }
    if (c === '"') { const got = str(); return { t: "str", s: got.s, bad: got.bad }; }
    for (const [word, made] of [["true", { t: "bool", b: true }], ["false", { t: "bool", b: false }], ["null", { t: "null" }]] as const) {
      if (text.startsWith(word, i)) { i += word.length; return made as J; }
    }
    const num = /^-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/.exec(text.slice(i, i + 400));
    if (!num) fail();
    i += num![0].length;
    return { t: "num", raw: num![0] };
  }
  try {
    const v = value(0);
    ws();
    return i === text.length ? v : undefined;
  } catch {
    return undefined;
  }
}

const enc = new TextEncoder();
export const bytes = (s: string): number => enc.encode(s).length;
/// The members of an object under one name: none, one, or more than one (which the contract weighs).
export const named = (o: J & { t: "obj" }, name: string): J[] => o.m.filter((m) => m.k === name && !m.kbad).map((m) => m.v);
/// An integer "written with digits alone", as a number where it is one in the range.
export function int(v: J | undefined, low: number, high: number): number | undefined {
  if (v?.t !== "num" || !/^(0|[1-9][0-9]*)$/.test(v.raw)) return undefined;
  const n = Number(v.raw);
  return v.raw.length <= 16 && n >= low && n <= high ? n : undefined;
}
/// A string that is text of `low` to `high` UTF-8 bytes.
export function text(v: J | undefined, low: number, high: number): string | undefined {
  if (v?.t !== "str" || v.bad) return undefined;
  const n = bytes(v.s);
  return n >= low && n <= high ? v.s : undefined;
}
