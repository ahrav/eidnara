// h284 rig, part 1: markers, made-up results of ten kinds, and the needles that find them.
import { createHash } from "node:crypto";
import { deflateSync } from "node:zlib";

export type HarnessName = "pi" | "oc";
export type Arm = "L" | "U";
export const KINDS = ["01binary", "02image", "03fivemb", "04longline", "05notebook", "06ansidiff", "07base64", "08bomnul", "09split", "10error"] as const;
export type Kind = (typeof KINDS)[number];
export const TAIL = '"Qv7';

export interface Run { harness: HarnessName; arm: Arm; kind: Kind; T: string; W: string; W2: string }
export interface Spec {
    /** Pi: content parts and details. */
    parts: Array<{ type: "text"; text: string } | { type: "image"; data: string; mimeType: string }>;
    details?: unknown;
    /** OpenCode: output, title, metadata, attachments. */
    output: string;
    title?: string;
    metadata?: Record<string, unknown>;
    attachments?: Array<{ type: "file"; mime: string; url: string; filename?: string }>;
    error?: string;
    /** Sub-markers used, by letter. */
    subs: string[];
}

function rng(seed: string): () => number {
    let state = createHash("sha256").update(seed).digest().readUInt32LE(0) || 1;
    return () => {
        state ^= state << 13; state >>>= 0; state ^= state >>> 17; state ^= state << 5; state >>>= 0;
        return state;
    };
}

export function newRun(harness: HarnessName, arm: Arm, kind: Kind, salt: string): Run {
    const next = rng(`${harness}${arm}${kind}${salt}`);
    const alnum = "abcdefghijkmnpqrstuvwxyz23456789";
    const word = (n: number) => Array.from({ length: n }, () => alnum[next() % alnum.length]).join("");
    const kk = kind.slice(0, 2);
    return { harness, arm, kind, T: `zq${harness === "pi" ? "p" : "o"}${arm}${kk}${word(6)}`, W: `nbw${word(7)}`, W2: `nba${word(7)}` };
}

const mk = (run: Run, sub: string) => `${run.T}${sub}${TAIL}`;

function png(comment: string): Buffer {
    const chunk = (type: string, data: Buffer) => {
        const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
        const out = Buffer.alloc(8 + data.length + 4);
        out.writeUInt32BE(data.length, 0);
        body.copy(out, 4);
        out.writeUInt32BE(Number(Bun.hash.crc32(body)) >>> 0, 8 + data.length);
        return out;
    };
    const ihdr = Buffer.from([0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]);
    const text = Buffer.concat([Buffer.from("Comment\0", "latin1"), Buffer.from(comment, "latin1")]);
    return Buffer.concat([
        Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
        chunk("IHDR", ihdr), chunk("tEXt", text), chunk("IDAT", deflateSync(Buffer.from([0, 0x80]))), chunk("IEND", Buffer.alloc(0)),
    ]);
}

function noise(run: Run, n: number): Buffer {
    const next = rng(`noise${run.T}`);
    return Buffer.from(Array.from({ length: n }, () => next() & 0xff));
}

export function makeSpec(run: Run): Spec {
    const { W, W2 } = run;
    const text = (t: string, subs: string[], extra: Partial<Spec> = {}): Spec => ({ parts: [{ type: "text", text: t }], output: t, subs, ...extra });
    switch (run.kind) {
        case "01binary": {
            const head = Buffer.from([0x7f, 0x45, 0x4c, 0x46, 2, 1, 1, 0, 0xff, 0xfe, 0x80, 0x81]);
            const bytes = Buffer.concat([head, noise(run, 400), Buffer.from(` ${W} ${W2} ${mk(run, "a")} `), noise(run, 400), Buffer.from([0, 0, 0xc3, 0x28])]);
            return text(bytes.toString("utf8"), ["a"]);
        }
        case "02image": {
            const b64 = png(`${W} ${W2} ${mk(run, "i")}`).toString("base64");
            const note = `Read image file [image/png] ${mk(run, "a")}`;
            return {
                parts: [{ type: "text", text: note }, { type: "image", data: b64, mimeType: "image/png" }],
                output: note, attachments: [{ type: "file", mime: "image/png", filename: "shot.png", url: `data:image/png;base64,${b64}` }], subs: ["a", "i"],
            };
        }
        case "03fivemb": {
            const line = (i: number) => `row ${String(i).padStart(7, "0")} of the made-up ledger, nothing of it is real, column c1 c2 c3 c4 c5 c6 c7 c8\n`;
            const count = Math.ceil((5 * 1024 * 1024) / line(0).length);
            const rows = Array.from({ length: count }, (_, i) => line(i));
            rows[0] = `${W} ${W2} ${mk(run, "h")}\n`;
            rows[count >> 1] = `middle ${mk(run, "m")}\n`;
            rows[count - 1] = `tail ${mk(run, "t")}\n`;
            return text(rows.join(""), ["h", "m", "t"]);
        }
        case "04longline": {
            const fill = (n: number) => "lorem".repeat(Math.ceil(n / 5)).slice(0, n);
            return text(`${mk(run, "h")} ${W} ${W2} ${fill(99_900)}${mk(run, "m")}${fill(99_900)}${mk(run, "t")}`, ["h", "m", "t"]);
        }
        default:
            return makeSpec2(run, text);
    }
}
function makeSpec2(run: Run, text: (t: string, subs: string[], extra?: Partial<Spec>) => Spec): Spec {
    const { W, W2 } = run;
    switch (run.kind) {
        case "05notebook": {
            const nb = {
                cells: [{ cell_type: "code", execution_count: 1, source: ["print(load())\n"], outputs: [
                    { output_type: "stream", name: "stdout", text: [`${W} ${W2} ${mk(run, "a")}\n`] },
                    { output_type: "display_data", data: { "image/png": png(`cell ${mk(run, "i")}`).toString("base64") }, metadata: {} },
                ] }],
                metadata: { kernelspec: { name: "made-up" } }, nbformat: 4, nbformat_minor: 5,
            };
            return text(JSON.stringify(nb, null, 1), ["a", "i"]);
        }
        case "06ansidiff":
            return text(`\u001b[1mdiff --git a/conf.toml b/conf.toml\u001b[0m\n\u001b[36m@@ -1,3 +1,3 @@\u001b[0m\n\u001b[31m-key = "old"\u001b[0m\n\u001b[32m+key = ${mk(run, "a")} ${W} ${W2}\u001b[0m\n unchanged\n`, ["a"]);
        case "07base64": {
            const payload = Buffer.concat([Buffer.from(`${W} ${W2} ${mk(run, "a")} `), noise(run, 300)]);
            return text(`-----BEGIN MADE-UP DATA-----\n${payload.toString("base64")}\n-----END MADE-UP DATA-----\n`, ["a"]);
        }
        case "08bomnul":
            return text(`\uFEFFline one\r\nline two\r${W} ${W2}\nnul\u0000${mk(run, "a")}\u0000end\r\n`, ["a"]);
        case "09split": {
            const a = `first block ${mk(run, "a")} ${W} ${W2}`;
            const details = { note: mk(run, "d"), nested: { deep: mk(run, "x") } };
            return {
                parts: [{ type: "text", text: a }, { type: "text", text: `second block ${mk(run, "b")}` }, { type: "text", text: `third block ${mk(run, "c")}` }],
                details, output: a, title: `probe ${mk(run, "t")}`, metadata: details,
                attachments: [{ type: "file", mime: "text/plain", filename: `notes-${run.T}f.txt`, url: `data:text/plain;base64,${Buffer.from(`attached ${mk(run, "c")}`).toString("base64")}` }],
                subs: ["a", "b", "c", "d", "x", "t", "f"],
            };
        }
        default: {
            const error = `probe failed: upstream answered ${mk(run, "a")} ${W} ${W2}`;
            return { parts: [{ type: "text", text: error }], output: error, error, subs: ["a"] };
        }
    }
}

export interface Needle { id: string; form: string; bytes: Buffer }

function b64Variants(s: string): string[] {
    const raw = Buffer.from(s, "utf8");
    const out: string[] = [];
    for (let k = 0; k < 3; k += 1) {
        let enc = Buffer.concat([Buffer.alloc(k, 0x41), raw]).toString("base64").replace(/=+$/, "");
        if ((k + raw.length) % 3 !== 0) enc = enc.slice(0, -1);
        out.push(enc.slice([0, 2, 3][k] as number));
    }
    return out;
}

/** The needles of a run: each sub-marker, the two neighbour words, and the result's sizes and digests. */
export function needlesOf(run: Run, spec: Spec): Needle[] {
    const needles: Needle[] = [];
    const add = (id: string, s: string, whole: string | null = s) => {
        needles.push({ id, form: "raw", bytes: Buffer.from(s, "utf8") });
        if (whole === null) return;
        b64Variants(whole).forEach((v, k) => {
            needles.push({ id, form: `b64-${k}`, bytes: Buffer.from(v, "latin1") });
            const url = v.replaceAll("+", "-").replaceAll("/", "_");
            if (url !== v) needles.push({ id, form: `b64url-${k}`, bytes: Buffer.from(url, "latin1") });
        });
        needles.push({ id, form: "utf16le", bytes: Buffer.from(whole, "utf16le") });
        needles.push({ id, form: "hex", bytes: Buffer.from(Buffer.from(whole, "utf8").toString("hex"), "latin1") });
    };
    for (const sub of spec.subs) add(sub, `${run.T}${sub}`, sub === "f" ? null : `${run.T}${sub}${TAIL}`);
    add("W", run.W);
    add("W2", run.W2);
    const texts = [spec.output, ...spec.parts.map((p) => (p.type === "text" ? p.text : p.data))];
    const sha = (t: string) => createHash("sha256").update(t, "utf8").digest("hex");
    for (const t of new Set(texts)) needles.push({ id: "sha256", form: "hex", bytes: Buffer.from(sha(t), "latin1") });
    return needles;
}

export function sizesOf(spec: Spec): { bytes: number; chars: number } {
    return { bytes: Buffer.byteLength(spec.output, "utf8"), chars: spec.output.length };
}

export interface Hit { id: string; form: string; count: number; shapes: Record<string, number>; sample: string }

/** Every needle that `buf` holds: how often, in which shape behind a raw sub-marker, and the bytes around the first. */
export function hitsIn(buf: Buffer, needles: Needle[]): Hit[] {
    const hits: Hit[] = [];
    for (const needle of needles) {
        let at = buf.indexOf(needle.bytes);
        if (at < 0) continue;
        const hit: Hit = { id: needle.id, form: needle.form, count: 0, shapes: {}, sample: "" };
        const from = Math.max(0, at - 40);
        hit.sample = buf.subarray(from, at + needle.bytes.length + 40).toString("latin1").replace(/[^\x20-\x7e]/g, ".");
        while (at >= 0 && hit.count < 500) {
            hit.count += 1;
            if (needle.form === "raw" && needle.id.length === 1) {
                const tail = buf.subarray(at + needle.bytes.length, at + needle.bytes.length + 10).toString("latin1");
                const shape = tail.startsWith('"Qv7') ? "plain" : tail.startsWith('\\"Qv7') ? "json-escaped" : tail.startsWith('\\\\\\"Qv7') ? "json-escaped-twice" : `other:${tail.slice(0, 4).replace(/[^\x20-\x7e]/g, ".")}`;
                hit.shapes[shape] = (hit.shapes[shape] ?? 0) + 1;
            }
            at = buf.indexOf(needle.bytes, at + 1);
        }
        hits.push(hit);
    }
    return hits;
}
