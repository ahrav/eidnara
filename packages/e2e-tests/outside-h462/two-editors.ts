/**
 * Outside seat h462 (use, ergonomics; O5.3): two editors on one history, read at the provider.
 *
 * One OpenCode 1.19.6 session over the repository's own runner (mock provider, fixture daemon), with Eidnara
 * folding. The user's own `opencode.json` holds `compaction.auto` and `compaction.prune` at `false`, as
 * `eidnara setup` leaves them. The arms differ only in a project file of OpenCode's and in the directory the
 * session starts in:
 *
 *   control     no project file; the session starts in `<project>/packages/app`
 *   above-auto  `<project>/opencode.json` holds `{"compaction":{"auto":true}}`; the session starts in
 *               `<project>/packages/app` (state a06 of the matrix: `eidnara doctor` says "No conflicts detected")
 *   root-auto   the same file; the session starts in `<project>` (state a04: the plugin turns itself off)
 *
 * Usage: cd packages/e2e-tests && H462_OUT=<dir> TMPDIR=<dir> bun outside-h462/two-editors.ts <arm>...
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv, pluginEntryPath } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";

const OUT = process.env.H462_OUT ?? "/tmp/h462-out";
const TOKEN = "zq17";
const STATEMENT = `From now on, name every temporary file with the prefix ${TOKEN}.`;
type Request = { body: Record<string, unknown> };

const foldHeading = (r: Request) => /## (\d+-\d+) /.exec(JSON.stringify(r.body.messages ?? []))?.[1];
/** OpenCode's own compaction asks the model with its own prompt, which no request of a turn holds. */
const isOwnSummaryCall = (r: Request) => JSON.stringify(r.body.messages ?? []).includes("Here is the conversation so far") || JSON.stringify(r.body).includes("anchored summary");

function held(r: Request) {
    const wire = JSON.stringify(r.body.messages ?? []);
    const tools = ((r.body.tools ?? []) as { name: string }[]).map(({ name }) => name);
    return {
        fold: foldHeading(r) ?? "",
        statement: wire.includes(TOKEN),
        ownSummary: wire.includes("OC-OWN-SUMMARY"),
        whole: wire.length < 6_000 ? r.body.messages : undefined,
        shape: ((r.body.messages ?? []) as { role?: string; content?: unknown }[]).map(
            (m) => `${m.role}: ${JSON.stringify(m.content).replace(/\\n/g, " ").slice(0, 150)}`,
        ),
        eidnaraTools: tools.filter((name) => name.startsWith("eidnara")).length,
        otherEditorsTools: tools.filter((name) => /^(compress|prune|distill|discard|extract)$/.test(name)).join(","),
        dcpInSystem: /dcp|context pruning/i.test(JSON.stringify(r.body.system ?? "")),
        dcpInMessages: (wire.match(/dcp-|<dcp|message-id/gi) ?? []).length,
        messages: Array.isArray(r.body.messages) ? r.body.messages.length : 0,
        bytes: wire.length,
        first: JSON.stringify((r.body.messages as unknown[] | undefined)?.[0] ?? "")
            .replace(/\\n/g, " ")
            .slice(0, 110),
    };
}

/**
 * The session's turns: a label and the prompt's ballast in tokens. Four ordinary turns, a rule, one large message
 * (a pasted log, a file read), then five short turns. The provider counts each request by its bytes (see `counted`).
 */
const TURNS: [string, number][] = [
    ["turn-1", 2_000],
    ["turn-2", 2_000],
    ["turn-3", 2_000],
    ["turn-4", 2_000],
    ["statement", 0],
    ["large", Number(process.env.H462_LARGE ?? 19_500)],
    ["behind-1", 0],
    ["behind-2", 0],
    ["behind-3", 0],
    ["behind-4", 0],
    ["behind-5", 0],
];

/** What the scripted provider counts for a request: a quarter of the bytes of its messages, and 2,000 for the rest. */
const counted = (body: Record<string, unknown>) =>
    Math.ceil(JSON.stringify(body.messages ?? []).length / 4) + 2_000;

async function arm(name: string): Promise<void> {
    const env = createIsolatedEnv();
    execFileSync("git", ["init", "-q", env.workdir]);
    const start = name === "root-auto" ? env.workdir : join(env.workdir, "packages", "app");
    mkdirSync(start, { recursive: true });
    // The user's own file, as `eidnara setup` leaves it. The runner's file stands in the directory that
    // `OPENCODE_CONFIG_DIR` names, the last layer, and is made to say nothing of compaction (`compaction: {}`).
    mkdirSync(join(env.configDir, "opencode"), { recursive: true });
    writeFileSync(
        join(env.configDir, "opencode", "opencode.json"),
        name === "above-dcp"
            ? `${JSON.stringify({ plugin: [`file://${pluginEntryPath()}`], compaction: { auto: false, prune: false } })}\n`
            : '{"compaction": {"auto": false, "prune": false}}\n',
    );
    if (name === "above-dcp") {
        // What `opencode plugin @tarquinen/opencode-dcp@latest`, run in `<project>/packages/app`, wrote (state b14).
        mkdirSync(join(env.workdir, ".opencode"), { recursive: true });
        writeFileSync(
            join(env.workdir, ".opencode", "opencode.json"),
            '{"plugin": ["@tarquinen/opencode-dcp@latest"]}\n',
        );
    }
    if (name === "above-auto" || name === "root-auto")
        writeFileSync(join(env.workdir, "opencode.json"), '{"compaction": {"auto": true}}\n');
    if (name === "probe-info") {
        // A plugin behind Eidnara's that changes nothing and writes down the `info` of each message it is handed.
        mkdirSync(OUT, { recursive: true });
        const dump = JSON.stringify(join(OUT, "probe-info.jsonl"));
        writeFileSync(
            join(env.configDir, "probe-plugin.js"),
            [
                'import { appendFileSync } from "node:fs";',
                "export const Probe = async () => ({",
                '    "experimental.chat.messages.transform": async (_input, output) => {',
                "        const rows = output.messages.map((m) => ({",
                "            info: m.info,",
                '            parts: m.parts.map((p) => p.type + ":" + String(p.text || "").slice(0, 40)),',
                "        }));",
                `        appendFileSync(${dump}, JSON.stringify(rows) + "\\n");`,
                "    },",
                "});",
                "",
            ].join("\n"),
        );
    }
    if (name === "dcp-shim") {
        // A plugin between Eidnara's and DCP that gives a message the two fields DCP asks for where it lacks them.
        writeFileSync(
            join(env.configDir, "shim-plugin.js"),
            [
                "export const Shim = async () => ({",
                '    "experimental.chat.messages.transform": async (_input, output) => {',
                "        let n = 0;",
                "        for (const m of output.messages) {",
                '            if (typeof m.info.id !== "string") m.info.id = "msg_h462_injected_" + n++;',
                '            if (!m.info.time || typeof m.info.time.created !== "number") m.info.time = { created: 0 };',
                "        }",
                "    },",
                "});",
                "",
            ].join("\n"),
        );
    }
    const h = await RustTestHarness.create({
        env,
        modelContextLimit: 30_000,
        openCodeConfigExtra:
            name === "dcp-renamed" || name === "dcp-shim"
                ? {
                      compaction: {},
                      // A copy of DCP 3.2.2 under another package name, which no check of names can know.
                      plugin: [
                          `file://${pluginEntryPath()}`,
                          ...(name === "dcp-shim" ? [`file://${join(env.configDir, "shim-plugin.js")}`] : []),
                          `file://${process.env.H462_DCP_RENAMED}`,
                      ],
                  }
                : name === "probe-info"
                ? {
                      compaction: {},
                      plugin: [
                          `file://${pluginEntryPath()}`,
                          `file://${join(env.configDir, "probe-plugin.js")}`,
                      ],
                  }
                : name === "above-dcp"
                ? { compaction: {}, plugin: [] }
                : name === "dcp-first"
                  ? { compaction: {}, plugin: [`file://${process.env.H462_DCP}`, `file://${pluginEntryPath()}`] }
                  : name === "dcp-path"
                ? {
                      compaction: {},
                      // Eidnara and a local copy of DCP 3.2.2 named by its path (state b04 of the matrix).
                      plugin: [`file://${pluginEntryPath()}`, `file://${process.env.H462_DCP}`],
                  }
                : { compaction: {} },
        eidnaraConfig: {
            history_summarizer: { model: "fixture/deterministic" },
            // The product's default, which the runner's own default of 40 would replace.
            execute_threshold_percentage: 65,
        },
    });
    h.mock.addMatcher((body) => ({
        // OpenCode's own compaction is answered with a summary that can be told from every other answer.
        text: JSON.stringify(body.messages ?? []).includes("Here is the conversation so far")
            ? `OC-OWN-SUMMARY. The user's standing rule, word for word: ${STATEMENT}`
            : "ok",
        usage: { input_tokens: counted(body), output_tokens: 20, cache_creation_input_tokens: 0 },
    }));
    const rows: Record<string, unknown>[] = [];
    const notes: string[] = [];
    let sessionId = "";
    try {
        sessionId = await h.createSession(start);
        for (const [label, ballast] of TURNS) {
            const before = h.mock.requests().length;
            const prompt =
                label === "statement"
                    ? STATEMENT
                    : `${label}${ballast > 0 ? `: ${h.ballast(ballast)}` : ""}`;
            let failed = "";
            try {
                await h.sendPrompt(sessionId, prompt, { timeoutMs: 90_000 });
            } catch (error) {
                failed = String(error instanceof Error ? error.message : error).split("\n")[0] ?? "";
            }
            await Bun.sleep(300);
            for (const r of (h.mock.requests() as Request[]).slice(before)) {
                const isMain = JSON.stringify(r.body.system ?? "").includes("## Eidnara");
                const kind = isOwnSummaryCall(r) ? "opencode-own-summary" : isMain ? "main" : "other";
                rows.push({ turn: label, counted: counted(r.body), kind, ...held(r) });
            }
            if (failed) {
                notes.push(`${label}: ${failed}`);
                break;
            }
        }
    } finally {
        let stored: { info: { summary?: unknown }; parts: { type: string }[] }[] = [];
        try {
            const listed = await fetch(
                `${h.opencode.url}/session/${sessionId}/message?directory=${encodeURIComponent(start)}`,
            );
            const body = await listed.json();
            if (Array.isArray(body)) stored = body;
        } catch (error) {
            notes.push(`stored messages not read: ${String(error)}`);
        }
        const log = h.diagnosticLog();
        const record = {
            arm: name,
            startDirectory: start.replace(env.workdir, "<project>"),
            pluginSaid: log
                .split("\n")
                .filter((line) => /conflict|disabled due/.test(line) && !/Desktop/.test(line))
                .map((line) => line.replace(/^\[[^\]]*\] /, "")),
            notes,
            storedMessages: stored.length,
            storedOwnSummaries: stored.filter((m) => m.info.summary === true).length,
            storedCompactionParts: stored.filter((m) => m.parts.some((p) => p.type === "compaction")).length,
            ownSummaryCalls: rows.filter((row) => row.kind === "opencode-own-summary").length,
            mainRequests: rows.filter((row) => row.kind === "main").length,
            mainRequestsWithFold: rows.filter((row) => row.kind === "main" && row.fold !== "").length,
            passes: h
                .readRustPasses()
                .map(
                    (p) =>
                        `${p.decision}/${p.reason}/served_from=${p.servedFrom}/applied=${p.applied}/in=${p.inputCount}/out=${p.outputCount}/row=${p.rowVersion}`,
                ),
            rows,
        };
        mkdirSync(OUT, { recursive: true });
        writeFileSync(join(OUT, `${name}.json`), `${JSON.stringify(record, null, 1)}\n`);
        writeFileSync(join(OUT, `${name}.plugin-log.txt`), log.replaceAll(env.workdir, "<project>"));
        writeFileSync(join(OUT, `${name}.host-log.txt`), h.host.hostLog().replaceAll(env.workdir, "<project>").slice(-200_000));
        console.log(
            `[h462] ${name}: plugin said ${JSON.stringify(record.pluginSaid)}; notes ${JSON.stringify(notes)}; OpenCode's own summary calls ${record.ownSummaryCalls}; stored own summaries ${record.storedOwnSummaries}; main requests ${record.mainRequests}, with a fold ${record.mainRequestsWithFold}; passes ${record.passes.length}`,
        );
        for (const row of rows)
            console.log(
                `[h462] ${name} ${String(row.turn).padEnd(10)} counted=${String(row.counted).padEnd(6)} ${String(row.kind).padEnd(20)} fold=${String(row.fold).padEnd(6)} statement=${row.statement} ownSummary=${row.ownSummary} eidnaraTools=${row.eidnaraTools} otherEditorsTools=${row.otherEditorsTools} dcpInSystem=${row.dcpInSystem} dcpInMessages=${row.dcpInMessages} messages=${row.messages} bytes=${row.bytes} first=${row.first}`,
            );
        await h.dispose();
    }
}

for (const name of process.argv.slice(2)) await arm(name);
