// Seat h182: counts, for one run directory, the rules of each person on every recorded surface.
// Run: bun h182-table.ts <run-dir>   (prints a chronological ledger in Markdown)
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { RULES, type Rule } from "./h182-rules";

const dir = process.argv[2] as string;
const records = readFileSync(join(dir, "records.jsonl"), "utf8")
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line) as Record<string, unknown>);

const bytes = (text: string): number => Buffer.byteLength(text, "utf8");
const A = RULES.filter((r) => r.who === "A" && r.token !== "zqshared");
const B = RULES.filter((r) => r.who === "B" && r.token !== "zqshared");
const shared = RULES.find((r) => r.token === "zqshared") as Rule;
const nameless = RULES.find((r) => r.who === "N") as Rule;

interface Count {
    a: string[];
    b: string[];
    shared: number;
    nameless: number;
    aBytes: number;
    bBytes: number;
}

/** Which rules stand in `text`: by token, and the bytes of each rule's whole sentence that stands there. */
export function count(text: string): Count {
    const present = (set: Rule[]): string[] => set.filter((r) => text.includes(r.token)).map((r) => r.id);
    const sentenceBytes = (set: Rule[]): number =>
        set.reduce((sum, r) => {
            const whole = r.text.replace(/\.$/, "");
            if (text.includes(whole)) return sum + bytes(r.text);
            return text.includes(r.token) ? sum + bytes(r.token) : sum;
        }, 0);
    return {
        a: present(A),
        b: present(B),
        shared: text.split(shared.token).length - 1,
        nameless: text.split(nameless.token).length - 1,
        aBytes: sentenceBytes(A),
        bBytes: sentenceBytes(B),
    };
}

const cell = (c: Count, who: string): string => {
    const own = who === "A" ? c.a : who === "B" ? c.b : [];
    const other = who === "A" ? c.b : who === "B" ? c.a : [...c.a, ...c.b];
    const otherBytes = who === "A" ? c.bBytes : who === "B" ? c.aBytes : c.aBytes + c.bBytes;
    return `own ${own.length} [${own.join(" ")}] · other ${other.length} [${other.join(" ")}] · other bytes ${otherBytes} · shared ${c.shared} · nameless ${c.nameless}`;
};

const who = (key: unknown): string => String(key).slice(0, 1);
const lines: string[] = [];
const push = (surface: string, person: unknown, text: string, extra = ""): void => {
    lines.push(`| ${surface} | ${String(person)} | ${cell(count(text), who(person))} | ${extra} |`);
};

let phase = "";
for (const r of records) {
    switch (r.kind) {
        case "start":
            lines.push(`run: build ${r.build}, harness ${r.harness}, named ${r.named}`, "", "| surface | person | rules on it | more |", "|---|---|---|---|");
            break;
        case "block":
            phase = String(r.label);
            push(`block of a new session (${r.label})`, r.person, String(r.text), `${bytes(String(r.text))} bytes${r.found ? "" : ", NO REQUEST"}`);
            break;
        case "tool":
            push(`tool ${r.name} ${JSON.stringify(r.input).slice(0, 60)} (${r.label})`, r.person, String(r.text), `${bytes(String(r.text))} bytes`);
            break;
        case "command": {
            const shown = String(r.shown);
            const head = shown.split("\n").find((line) => /memories of|No memor|not found|Applied|applied|refused|Refused|unchanged|Nothing|waiting|dropped/i.test(line)) ?? "";
            push(`/${r.name} ${r.args} (${phase})`, r.person, shown, head.slice(0, 160).replaceAll("|", "/"));
            break;
        }
        case "kernel_rows": {
            const rows = r.rows as { summary: string; visibility: unknown; domain: unknown }[];
            const memory = rows.filter((row) => row.domain === "memory");
            const visible = memory.filter((row) => row.visibility === "visible");
            push(`store read of the route, all rows (${r.label})`, r.person, memory.map((row) => row.summary).join("\n"), `${memory.length} memory rows, ${visible.length} visible`);
            push(`store read of the route, visible rows (${r.label})`, r.person, visible.map((row) => row.summary).join("\n"));
            break;
        }
        case "gateway":
            push(`gateway Find and Read, versions ${JSON.stringify(r.versions)}`, r.name === "alice" ? "A(gateway alice)" : r.name === "bob" ? "B(gateway bob)" : "N(gateway nobody)", JSON.stringify(r.exchanges), `bind ${JSON.stringify((r.exchanges as { bind?: unknown }[])[0]?.bind).slice(0, 140)} ${String(r.stderr).slice(0, 120).replaceAll("\n", " ")}`);
            break;
        case "dialog":
            lines.push(`| dialog of Pi (${phase}) | ${r.person} | ${String(r.title)} :: ${String(r.message).slice(0, 300).replaceAll("\n", " ").replaceAll("|", "/")} | declined |`);
            break;
        case "capture_status":
            lines.push(`| capture queue counts (${r.label}) | ${r.person} | ${JSON.stringify(r.status)} | |`);
            break;
        case "capture_wait_failed":
            lines.push(`| capture wait FAILED (${r.label}) | ${r.person} | ${String(r.error).slice(0, 200).replaceAll("\n", " ")} | |`);
            break;
        case "marks":
        case "erase_targets":
            lines.push(`| ${r.kind} | ${r.person ?? ""} | ${JSON.stringify(r)} | |`);
            break;
        default:
            break;
    }
}

// What each extractor request was offered of the other person's rules.
if (existsSync(join(dir, "extractor-calls.json"))) {
    const calls = JSON.parse(readFileSync(join(dir, "extractor-calls.json"), "utf8")) as { messages: { role: string; text: string }[]; existing: { content: string; can_replace: boolean; user_statement?: boolean }[]; answer: { decisions: { memories: Record<string, unknown>[] }[] } }[];
    lines.push("", "| extractor request (messages of) | offered existing memories | answered |", "|---|---|---|");
    for (const call of calls) {
        const said = count(call.messages.filter((m) => m.role === "user").map((m) => m.text).join("\n"));
        const offered = count(call.existing.map((e) => e.content).join("\n"));
        const speaker = said.a.length > 0 ? "A" : said.b.length > 0 ? "B" : said.nameless > 0 ? "N" : said.shared > 0 ? "A-or-B(shared)" : "-";
        const memories = call.answer.decisions.flatMap((d) => d.memories);
        if (speaker === "-" && memories.length === 0) continue;
        lines.push(`| ${speaker}: ${[...said.a, ...said.b].join(" ")}${said.shared ? " shared" : ""}${said.nameless ? " N1" : ""} | ${call.existing.length} offered: A [${offered.a.join(" ")}] B [${offered.b.join(" ")}] shared ${offered.shared} nameless ${offered.nameless}; can_replace ${call.existing.filter((e) => e.can_replace).length} | ${memories.length} memories, replaces ${memories.filter((m) => m.replaces !== undefined).length}, duplicate_of ${memories.filter((m) => m.duplicate_of !== undefined).length} |`);
    }
}

// The logs.
lines.push("", "| log | rules in it | bytes |", "|---|---|---|");
for (const name of ["host.log", "pi-log-A.txt", "pi-log-B.txt", "pi-log-N.txt", "opencode-stderr-A.txt", "opencode-stderr-B.txt", "opencode-stderr-N.txt"]) {
    const path = join(dir, name);
    if (!existsSync(path)) continue;
    const text = readFileSync(path, "utf8");
    const c = count(text);
    lines.push(`| ${name} | A [${c.a.join(" ")}] B [${c.b.join(" ")}] shared ${c.shared} nameless ${c.nameless} | ${bytes(text)} |`);
}
console.log(lines.join("\n"));
