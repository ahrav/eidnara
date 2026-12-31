// Seat h391: the README's "Handing one workspace's memory to another data root" and the archive, over a project
// whose memory holds named files: what a session is given while the project is archived, whether the exported file
// holds the paths, and what comes back with a restore.
import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, namedRows, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });

it("archives, exports and restores a project with named files", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "export", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    const note = (step: string, saw: unknown) => {
        rows.push({ step, saw });
        rig.record("export.json", rows);
        console.log(`${step}: ${JSON.stringify(saw).slice(0, 500)}`);
    };
    try {
        const root = rig.project("export", { "NOTICE.txt": "a project\n", "src/a.rs": "// a\n", "ops/secret-plan.md": "# plan\n" });
        const s1 = await rig.open(root);
        for (const file of ["src/a.rs", "ops/secret-plan.md"]) await s1.say("name", `Please read ${file} and keep it in mind.`, [read(file)], "Read.");
        await rig.settle(2_000);
        await s1.close();
        const first = async (step: string) => {
            const session = await rig.open(root);
            const turn = await session.say(`${step}.first`, "What should I know before I start?", [], "Nothing more.");
            await session.close();
            note(step, { blockBytes: turn.block.length, given: turn.named.map(listed), notices: turn.notices });
        };
        await first("a new session before the archive");
        note("workspace archive", rig.hostCli("workspace", "archive", "--workspace", "any", "--directory", root, "--operator", "seat-h391"));
        await first("a new session while the project is archived");
        const file = join(rig.env.baseDir, "export.out");
        note("workspace export", rig.hostCli("workspace", "export", "--workspace", "any", "--directory", root, "--operator", "seat-h391", "--to", file));
        if (existsSync(file)) {
            const bytes = readFileSync(file);
            note("the exported file", { bytes: statSync(file).size, holdsSrcA: bytes.includes("src/a.rs"), holdsSecretPlan: bytes.includes("ops/secret-plan.md"), holdsNfu: bytes.includes("nfu_"), head: bytes.subarray(0, 300).toString("utf8") });
        } else note("the exported file", "no file was written");
        note("the records while archived", namedRows(rig.dataDir).map((row) => `${row.path} invalidated=${row.invalidated}`));
        note("workspace restore", rig.hostCli("workspace", "restore", "--workspace", "any", "--directory", root, "--operator", "seat-h391"));
        await first("a new session behind the restore");
        expect(rows.length).toBeGreaterThan(6);
    } finally {
        rig.record("export.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 600_000);
