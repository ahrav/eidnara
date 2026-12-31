// Seat h391: lists every table of every SQLite file below a directory with its row count, and searches every cell,
// as it stands and as it inflates (zstd, zlib, gzip, raw deflate), for the words given behind the directory.
import { Database } from "bun:sqlite";
import { filesBelow } from "./lib.ts";

const [dir, ...words] = process.argv.slice(2);
if (!dir) throw new Error("usage: bun inspect.ts <directory> <word>...");
const inflations: Array<[string, (cell: Uint8Array) => Uint8Array]> = [
    ["zstd", (cell) => Bun.zstdDecompressSync(cell)],
    ["gzip", (cell) => Bun.gunzipSync(cell)],
    ["zlib", (cell) => Bun.inflateSync(cell)],
];
for (const file of filesBelow(dir)) {
    const head = await Bun.file(file).slice(0, 15).text();
    if (head !== "SQLite format 3") continue;
    const db = new Database(file, { readonly: true });
    console.log(`== ${file.slice(dir.length + 1)}`);
    for (const { name: table } of db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all()) {
        let rows: Array<Record<string, unknown>> = [];
        try {
            rows = db.query<Record<string, unknown>, []>(`SELECT * FROM "${table}"`).all();
        } catch (error) {
            console.log(`  ${table}: NOT READ (${String(error).slice(0, 80)})`);
            continue;
        }
        const found = new Map<string, number>();
        let blobs = 0;
        for (const row of rows)
            for (const [column, value] of Object.entries(row)) {
                const forms: Array<[string, Buffer]> = [];
                if (typeof value === "string") forms.push(["text", Buffer.from(value)]);
                else if (value instanceof Uint8Array) {
                    blobs += 1;
                    forms.push(["blob", Buffer.from(value)]);
                    for (const [name, inflate] of inflations) {
                        try {
                            forms.push([name, Buffer.from(inflate(value))]);
                        } catch {
                            // The cell is no stream of this kind.
                        }
                    }
                }
                for (const [form, bytes] of forms)
                    for (const word of words)
                        if (bytes.includes(word)) found.set(`${column} as ${form} holds ${word}`, (found.get(`${column} as ${form} holds ${word}`) ?? 0) + 1);
            }
        const shown = [...found].map(([what, count]) => `${what} in ${count} cell(s)`).join("; ");
        if (rows.length > 0) console.log(`  ${table}: ${rows.length} row(s), ${blobs} blob cell(s)${shown ? `; ${shown}` : ""}`);
    }
    db.close();
}
