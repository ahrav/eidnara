// A digest of one or more obs.jsonl of h282-clock-walk.ts: bun digest.ts <dir>...
interface Row {
    harness: string;
    row: number;
    role: string;
    text: string;
    commit_seq: number | null;
    abandoned_at_ms: number | null;
    last_error: string | null;
}
interface Memory {
    text: unknown;
    visibility: unknown;
}

const WORDS: Record<string, string> = {
    zq17: "a1",
    wq22: "a2",
    ob31: "b1",
    wm41: "w1",
    wm42: "w2",
    wm43: "w3",
    kv88: "c1",
    dn51: "d1",
    dn52: "d2",
    dn53: "d3",
};
const wordsIn = (text: string): string =>
    Object.entries(WORDS)
        .filter(([word]) => text.includes(word))
        .map(([, name]) => name)
        .join(",") || "-";
const NOISE =
    /first_divergence|pass-timing|source capture memory decisions|was read whole and leaves memory on|activation gate closed|"status":"ready"/;
for (const dir of process.argv.slice(2)) {
    const lines = (await Bun.file(`${dir}/obs.jsonl`).text())
        .trim()
        .split("\n")
        .map((line) => JSON.parse(line));
    console.log(`\n######## ${dir.split("/").at(-1)}`);
    for (const o of lines) {
        if (o.queue) {
            const q = o.queue as Row[];
            const of = (rows: Row[]) =>
                rows
                    .map((r) => `${r.harness[0]}${r.row}${r.role === "user" ? "u" : "a"}`)
                    .join(" ");
            const read = q.filter((r) => r.commit_seq !== null);
            const gone = q.filter((r) => r.abandoned_at_ms !== null);
            const waits = q.filter((r) => r.commit_seq === null && r.abandoned_at_ms === null);
            const stored = Array.isArray(o.stored)
                ? (o.stored as Memory[])
                      .map(
                          (m) =>
                              `${wordsIn(String(m.text))}${m.visibility === "visible" ? "" : `(${m.visibility})`}`,
                      )
                      .join(" ")
                : JSON.stringify(o.stored);
            console.log(`== ${o.label}`);
            console.log(
                `   status ${JSON.stringify(o.status)} | queue: read ${read.length} [${of(read)}] waits ${waits.length} [${waits.map((r) => `${r.harness[0]}${r.row}${r.role[0]}:${wordsIn(r.text)}:${r.last_error ?? ""}`).join(" ")}] gone ${gone.length} [${gone.map((r) => `${r.harness[0]}${r.row}:${r.last_error}`).join(" ")}]`,
            );
            console.log(`   memory: ${stored}`);
            for (const line of (o.daemon_log ?? []).filter(
                (l: string) => /^\d{4}-\d\d-\d\dT/.test(l) && !NOISE.test(l),
            ))
                console.log(`   log: ${line.slice(0, 330)}`);
            for (const shown of o.pi_shown ?? []) {
                const e = JSON.parse(shown.endsWith("}") ? shown : "{}");
                if (e.method === "setStatus" && /^eidnara: /.test(e.statusText ?? "")) continue;
                console.log(
                    `   pi-ui: ${e.method} ${e.notifyType ?? ""} ${JSON.stringify(e.message ?? e.statusText ?? shown).slice(0, 500)}`,
                );
            }
        } else if (o.act === "block")
            console.log(
                `-- block ${o.label} via ${o.via}: ${o.got_request ? o.lines.map((l: string) => wordsIn(l)).join(" ") : "NO REQUEST"} (${o.block_chars} chars)`,
            );
        else if (o.act === "status")
            console.log(
                `-- status at ${o.at}: ${String(o.text)
                    .split("\n")
                    .filter((l: string) => /apture|memor|wait|clock|sampled/i.test(l))
                    .join(" / ")
                    .slice(0, 1200)}`,
            );
        else if (o.act === "failed") console.log(`-- FAILED ${o.error.slice(0, 1200)}`);
        else if (o.act === "plan" || o.act === "settings-file-stamped")
            console.log(`-- ${JSON.stringify(o)}`);
    }
}

export {};
