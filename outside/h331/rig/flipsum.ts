// Seat h331: what each phase of a turned switch showed: bun flipsum.ts <replicate> > out/flips-r<replicate>.json
import { existsSync, readFileSync } from "node:fs";
import { S } from "./lib";

const rep = process.argv[2] ?? "1";
const PAIRS = ["1111:0111", "1111:1011", "1111:1101", "1111:1110", "0111:1111", "1011:1111", "1101:1111", "1110:1111"];
type Step = Record<string, any>;
const all: Record<string, unknown> = {};
for (const h of ["pi", "oc"])
    for (const pair of PAIRS) {
        const [from, to] = pair.split(":") as [string, string];
        const cell = `${h}-f${from}-t${to}-r${rep}`;
        const file = `${S}/out/${cell}.json`;
        if (!existsSync(file)) {
            all[cell] = { missing: true };
            continue;
        }
        const o = JSON.parse(readFileSync(file, "utf8")) as Record<string, any>;
        const steps = o.steps as Step[];
        const phase = (p: string, word: string): Record<string, unknown> => {
            const typed = steps.filter((s) => typeof s.step === "string" && s.step.startsWith(`${p} `) && s.turn !== undefined);
            const requests = typed.flatMap((s) => (s.modelWasSent ?? []) as Step[]);
            const own = [...typed.flatMap((s) => (s.ownCalls ?? []) as Step[]), ...(((steps.find((s) => s.step === `${p} wait: the product's own calls`)?.ownCalls ?? []) as Step[]))];
            const status = String(steps.find((s) => s.step === `${p} /eidnara-status`)?.said ?? "");
            const list = String(steps.find((s) => s.step === `${p} /eidnara-memory-mark list`)?.said ?? "");
            const line = (text: string, re: RegExp): string => text.split("\n").find((l) => re.test(l))?.trim() ?? "";
            return {
                blocks: requests.map((r) => `${r.blockBytes}:${r.blockHas}`).join(" "),
                reduceOffered: requests.map((r) => ((r.eidnaraTools ?? []) as string[]).includes("eidnara_reduce") ? "y" : "n").join(""),
                captureCallsWithWord: own.filter((c) => c.caller === "memory_capture" && String(c.requestHas).includes(word)).length,
                captureCalls: own.filter((c) => c.caller === "memory_capture").length,
                otherCalls: [...new Set(own.filter((c) => c.caller !== "memory_capture").map((c) => c.caller as string))].join(","),
                statusCompaction: line(status, /^\*\*Compaction/).slice(0, 200),
                statusMemory: line(status, /^\*\*Memory/).slice(0, 420),
                statusMemories: line(status, /^- Memories:/),
                statusFold: [line(status, /^- On disk:/), line(status, /^- Plugin startup:/), line(status, /^- Daemon applied/)].filter(Boolean).map((l) => l.slice(0, 150)),
                listHead: line(list, /memor(y|ies) of|No memor|no memor/i).replace(/ of \/\S+/, "").slice(0, 120),
                listRules: list.split("\n").filter((l) => /^\s+block:/.test(l)).map((l) => /(ostrava|zq17|kestrelbox|quillcheck)/.exec(l)?.[1] ?? "?").join(","),
                listLegend: line(list, /auto_inject/).slice(0, 220),
                listWaiting: line(list, /wait/).slice(0, 220),
                told: typed.flatMap((s) => (s.toldUnasked ?? []) as string[]).map((t) => t.slice(0, 500)),
            };
        };
        const open = (name: string): string[] => ((steps.find((s) => typeof s.step === "string" && s.step.startsWith(name))?.toldAtOpen ?? []) as string[]).filter((t) => !/eidnara: [\d.,K-]+ \(/.test(t)).map((t) => t.slice(0, 500));
        all[cell] = {
            from,
            to,
            A: phase("A", "ostrava"),
            B: phase("B", "zq17"),
            C: phase("C", "kestrelbox"),
            D: phase("D", "quillcheck"),
            toldAtOpen: { s1: open("S1 opened"), s2: open("S2 opened"), s3: open("S3 opened") },
            setupBehindChange: o.setupBehindChange ? String(o.setupBehindChange).split("\n").filter((l: string) => /HistorySummarizer:|Compaction:|exit/.test(l)).join(" | ").replace(/\s+/g, " ").slice(0, 500) : "",
            calls: o.callsByCaller,
            captureJobs: o.rows?.captureJobs,
            restartSaid: String(steps.find((s) => s.step === "eidnara daemon restart")?.said ?? "").split("\n")[0],
        };
    }
console.log(JSON.stringify(all, null, 1));
