/**
 * Outside seat h462 (use, ergonomics; O5.3): OpenCode's own pruning of old tool output inside a session that
 * Eidnara serves, read at the provider.
 *
 * One OpenCode 1.19.6 session over the repository's own runner (mock provider, fixture daemon), a model of 200,000
 * tokens, Eidnara folding with the product's default threshold. The user's own `opencode.json` holds
 * `compaction.auto` and `compaction.prune` at `false`, as `eidnara setup` leaves them. Eight turns in which the
 * scripted model runs one `bash` command of about 48,000 bytes of output, then two short turns.
 *
 *   control      no project file; the session starts in `<project>/packages/app`
 *   above-prune  `<project>/opencode.json` holds `{"compaction":{"prune":true}}`; the session starts in
 *                `<project>/packages/app` (state a07 of the matrix: `eidnara doctor` says "No conflicts detected")
 *
 * Usage: cd packages/e2e-tests && H462_OUT=<dir> TMPDIR=<dir> bun outside-h462/prune.ts <arm>...
 */
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";

const OUT = process.env.H462_OUT ?? "/tmp/h462-out";
/** The text OpenCode 1.19.6 puts in the place of a tool output that its pruning cleared. */
const CLEARED = "[Old tool result content cleared]";
type Request = { body: Record<string, unknown> };
type Block = { type?: string; content?: unknown };

const counted = (body: Record<string, unknown>) =>
    Math.ceil(JSON.stringify(body.messages ?? []).length / 4) + 2_000;

function toolResults(body: Record<string, unknown>): string[] {
    const messages = (body.messages ?? []) as { content?: unknown }[];
    return messages.flatMap(({ content }) =>
        (Array.isArray(content) ? (content as Block[]) : [])
            .filter((block) => block.type === "tool_result")
            .map((block) => JSON.stringify(block.content ?? "")),
    );
}

async function arm(name: string): Promise<void> {
    const env = createIsolatedEnv();
    execFileSync("git", ["init", "-q", env.workdir]);
    const start = join(env.workdir, "packages", "app");
    mkdirSync(start, { recursive: true });
    mkdirSync(join(env.configDir, "opencode"), { recursive: true });
    writeFileSync(
        join(env.configDir, "opencode", "opencode.json"),
        '{"compaction": {"auto": false, "prune": false}}\n',
    );
    if (name === "above-prune")
        writeFileSync(join(env.workdir, "opencode.json"), '{"compaction": {"prune": true}}\n');
    const h = await RustTestHarness.create({
        env,
        modelContextLimit: 200_000,
        openCodeConfigExtra: { compaction: {}, permission: { bash: "allow" } },
        eidnaraConfig: {
            history_summarizer: { model: "fixture/deterministic" },
            execute_threshold_percentage: 65,
        },
    });
    let calls = 0;
    h.mock.addMatcher((body) => {
        const usage = { input_tokens: counted(body), output_tokens: 20, cache_creation_input_tokens: 0 };
        const last = JSON.stringify(((body.messages ?? []) as unknown[]).at(-1) ?? "");
        const step = /run step (\d+)\b/.exec(last)?.[1];
        const hasTools = Array.isArray(body.tools) && body.tools.length > 0;
        if (!hasTools || step === undefined || last.includes('"tool_result"')) return { text: "ok", usage };
        calls += 1;
        const line = `step ${step} `.padEnd(199, "abcdefghij");
        return {
            content: [
                {
                    type: "tool_use",
                    id: `toolu_h462_${calls}`,
                    name: "bash",
                    input: { command: `yes '${line}' | head -240`, description: `Prints the lines of step ${step}` },
                },
            ],
            stop_reason: "tool_use" as const,
            usage,
        };
    });
    const rows: Record<string, unknown>[] = [];
    const notes: string[] = [];
    try {
        const sessionId = await h.createSession(start);
        const turns = [...Array.from({ length: 8 }, (_, i) => `run step ${i + 1}`), "a short turn", "another short turn"];
        for (const prompt of turns) {
            const before = h.mock.requests().length;
            try {
                await h.sendPrompt(sessionId, prompt, { timeoutMs: 120_000 });
            } catch (error) {
                notes.push(`${prompt}: ${String(error instanceof Error ? error.message : error).split("\n")[0]}`);
                break;
            }
            await Bun.sleep(300);
            for (const r of (h.mock.requests() as Request[]).slice(before)) {
                if (!JSON.stringify(r.body.system ?? "").includes("## Eidnara")) continue;
                const results = toolResults(r.body);
                rows.push({
                    turn: prompt,
                    counted: counted(r.body),
                    toolResults: results.length,
                    cleared: results.filter((text) => text.includes(CLEARED)).length,
                    whole: results.filter((text) => text.length > 40_000).length,
                    eidnaraTools: ((r.body.tools ?? []) as { name: string }[]).filter(({ name }) =>
                        name.startsWith("eidnara"),
                    ).length,
                    bytes: JSON.stringify(r.body.messages ?? []).length,
                });
            }
        }
    } finally {
        const log = h.diagnosticLog();
        const record = {
            arm: name,
            pluginSaid: log
                .split("\n")
                .filter((line) => /conflict|disabled due/.test(line) && !/Desktop/.test(line))
                .map((line) => line.replace(/^\[[^\]]*\] /, "")),
            notes,
            toolCalls: calls,
            passes: h
                .readRustPasses()
                .map((p) => `${p.decision}/${p.reason}/applied=${p.applied}/in=${p.inputCount}/out=${p.outputCount}/row=${p.rowVersion}`),
            logLinesNamingPrune: log.split("\n").filter((line) => /prun|cleared|compacted/i.test(line)).length,
            rows,
        };
        mkdirSync(OUT, { recursive: true });
        writeFileSync(join(OUT, `${name}.json`), `${JSON.stringify(record, null, 1)}\n`);
        writeFileSync(join(OUT, `${name}.plugin-log.txt`), log.replaceAll(env.workdir, "<project>"));
        console.log(`[h462] ${name}: plugin said ${JSON.stringify(record.pluginSaid)}; notes ${JSON.stringify(notes)}; tool calls ${calls}; passes ${record.passes.length}`);
        for (const row of rows)
            console.log(`[h462] ${name} ${String(row.turn).padEnd(18)} counted=${String(row.counted).padEnd(6)} toolResults=${row.toolResults} cleared=${row.cleared} whole=${row.whole} eidnaraTools=${row.eidnaraTools} bytes=${row.bytes}`);
        await h.dispose();
    }
}

for (const name of process.argv.slice(2)) await arm(name);
