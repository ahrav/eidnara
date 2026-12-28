// Seat h209 (outside, explore, fields): the made-up content of the twelve kinds of part.
//   bun gen.ts <dir>
// Every byte is made up here: pictures of seeded noise, a PDF written by hand, lines of invented text.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { crc32, deflateSync } from "node:zlib";

const dir = process.argv[2];
if (!dir) throw new Error("usage: bun gen.ts <dir>");
mkdirSync(dir, { recursive: true });

// A seeded generator, so that two runs of this file write the same bytes.
let state = 0x2f6e2b1;
const next = () => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    return state >>> 0;
};
const noise = (n: number): Buffer => {
    const b = Buffer.alloc(n);
    for (let i = 0; i + 4 <= n; i += 4) b.writeUInt32LE(next(), i);
    for (let i = n - (n % 4); i < n; i += 1) b[i] = next() & 0xff;
    return b;
};
const chunk = (type: string, data: Buffer): Buffer => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(data.length, 0);
    head.write(type, 4, "latin1");
    const tail = Buffer.alloc(4);
    tail.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])) >>> 0, 0);
    return Buffer.concat([head, data, tail]);
};
/** A PNG of `w` by `h` pixels of RGB noise: noise does not compress, so the file holds about w*h*3 bytes. */
export function png(w: number, h: number): Buffer {
    const ihdr = Buffer.alloc(13);
    ihdr.writeUInt32BE(w, 0);
    ihdr.writeUInt32BE(h, 4);
    ihdr[8] = 8;
    ihdr[9] = 2;
    const raw = Buffer.alloc(h * (1 + w * 3));
    const pixels = noise(w * h * 3);
    for (let y = 0; y < h; y += 1) pixels.copy(raw, y * (1 + w * 3) + 1, y * w * 3, (y + 1) * w * 3);
    return Buffer.concat([
        Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
        chunk("IHDR", ihdr),
        chunk("IDAT", deflateSync(raw, { level: 1 })),
        chunk("IEND", Buffer.alloc(0)),
    ]);
}
const put = (name: string, data: Buffer | string) => {
    writeFileSync(join(dir, name), data);
    console.log(`${name}\t${Buffer.byteLength(data)} bytes`);
};

put("img50k.png", png(128, 128));
put("img5m.png", png(1290, 1290));
put("img1.png", png(1, 1));
put("shot400k.png", png(366, 366));
for (const side of [60, 82, 100, 115]) put(`png${side}.png`, png(side, side));

// A PDF of one page, written by hand: a line of text and an embedded stream of noise.
{
    const text = "Standing rule 41: Sign every quarterly export of the zqpdf ledger with the team key.";
    const stream = `BT /F1 12 Tf 72 720 Td (${text}) Tj ET`;
    const blob = noise(300_000);
    const objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
        `<< /Length ${stream.length} >>\nstream\n${stream}\nendstream`,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ];
    const parts: Buffer[] = [Buffer.from("%PDF-1.4\n%\xe2\xe3\xcf\xd3\n", "latin1")];
    const offsets: number[] = [];
    let at = parts[0]?.length ?? 0;
    const add = (b: Buffer) => {
        parts.push(b);
        at += b.length;
    };
    objects.forEach((body, n) => {
        offsets.push(at);
        add(Buffer.from(`${n + 1} 0 obj\n${body}\nendobj\n`, "latin1"));
    });
    offsets.push(at);
    add(Buffer.concat([Buffer.from(`6 0 obj\n<< /Length ${blob.length} >>\nstream\n`, "latin1"), blob, Buffer.from("\nendstream\nendobj\n", "latin1")]));
    const xref = at;
    let table = `xref\n0 7\n0000000000 65535 f \n`;
    for (const o of offsets) table += `${String(o).padStart(10, "0")} 00000 n \n`;
    add(Buffer.from(`${table}trailer\n<< /Size 7 /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`, "latin1"));
    put("doc.pdf", Buffer.concat(parts));
}

// Five megabytes of text: numbered lines of an invented log, one rule and one marker word in the middle.
{
    const WORDS = ["ledger", "import", "queue", "worker", "parser", "cache", "report", "schema", "export", "audit"];
    const lines: string[] = [];
    let size = 0;
    for (let n = 1; size < 5 * 1024 * 1024; n += 1) {
        const line =
            n === 40_000
                ? "Standing rule 42: Rotate the zqtext archive of the import queue every Friday. marker zqtextmarker"
                : `${String(n).padStart(7, "0")} ${WORDS[n % 10]} batch ${n * 7} of the ${WORDS[(n * 3) % 10]} wrote ${next() % 9000} rows in ${next() % 500} ms and left ${next() % 30} for the ${WORDS[(n * 7) % 10]}`;
        lines.push(line);
        size += line.length + 1;
    }
    put("text5m.txt", `${lines.join("\n")}\n`);
}

// One JSON object with five megabytes of base64 in a member.
put(
    "b64.json",
    JSON.stringify({
        name: "h209-blob",
        note: "Standing rule 43: Store every zqblob snapshot under the audit prefix. marker zqblobmarker",
        encoding: "base64",
        data: noise(Math.floor((5 * 1024 * 1024 * 3) / 4)).toString("base64"),
        bytes: Math.floor((5 * 1024 * 1024 * 3) / 4),
    }),
);

// A diff of 10,000 lines.
{
    const lines: string[] = [];
    for (let file = 0; lines.length < 10_000; file += 1) {
        lines.push(`diff --git a/src/mod_${file}/handler.rs b/src/mod_${file}/handler.rs`, `index ${(next() >>> 4).toString(16)}..${(next() >>> 4).toString(16)} 100644`, `--- a/src/mod_${file}/handler.rs`, `+++ b/src/mod_${file}/handler.rs`);
        for (let hunk = 0; hunk < 4 && lines.length < 10_000; hunk += 1) {
            lines.push(`@@ -${hunk * 40 + 1},12 +${hunk * 40 + 1},14 @@ fn handle_batch_${file}_${hunk}(queue: &Queue) {`);
            for (let l = 0; l < 20 && lines.length < 10_000; l += 1) {
                const sign = l % 5 === 1 ? "-" : l % 5 === 2 || l % 5 === 3 ? "+" : " ";
                lines.push(
                    file === 60 && hunk === 1 && l === 2
                        ? "+    // Standing rule 44: Guard every zqdiff handler with the batch lock. marker zqdiffmarker"
                        : `${sign}    let row_${l} = queue.take(${next() % 1000}).map(|r| r.total + ${next() % 100})?;`,
                );
            }
        }
    }
    put("diff10k.patch", `${lines.slice(0, 10_000).join("\n")}\n`);
}

// Files of other encodings, as bytes on disk.
put("latin1.txt", Buffer.from("Standing rule 45: Les cl\xe9s zqlatin de la file d'attente sont renouvel\xe9es \xe0 la fin du mois. caf\xe9 na\xefve \xfcber stra\xdfe\n".repeat(20), "latin1"));
put("utf16.txt", Buffer.concat([Buffer.from([0xff, 0xfe]), Buffer.from("Standing rule 46: Keep the zqwide report in the shared folder.\n".repeat(20), "utf16le")]));
put("nul.bin", Buffer.from(`head of a binary dump zqnulmarker\0\0\0\0Standing rule 47: Pad every zqnul record to eight bytes.\0\0tail\0${"\0".repeat(2000)}after two thousand NUL bytes zqnultail\n`, "latin1"));
// A text file for the file part by reference and inline.
{
    const lines: string[] = ["# Notes of the zqref module", "", "Standing rule 48: Review every zqref migration with the owner of the ledger. marker zqrefmarker", ""];
    for (let n = 1; n <= 300; n += 1) lines.push(`- note ${n}: the ${n % 2 ? "handler" : "worker"} of batch ${n} reads ${next() % 900} rows before the lock is taken.`);
    put("ref.txt", `${lines.join("\n")}\n`);
}
