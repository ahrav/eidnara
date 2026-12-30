/**
 * The forger (outside seat h305), end to end: the agent's memory tool as the road, the answer of `eidnara_search` as
 * the frame, and the mock provider as the recording proxy. A real Pi process with the built extension writes each
 * forgery of the answer's grammar with `eidnara_memory`, then searches for it, and the text of the search's
 * `tool_result` is read as the next request to the provider holds it.
 *
 * Run: `FORGER_OUT=<dir> bun test tests/forger-pi.test.ts` in `packages/e2e-tests`, behind the daemon's
 * `forger_block` and the plugin's `forger.test.ts`, which write `<dir>/search.jsonl`. The texts are that file's.
 * Writes `<dir>/search-e2e.jsonl` and `<dir>/search-e2e-table.txt`.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { appendFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createdId } from "../src/memory-tool-results";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";

const OUT = process.env.FORGER_OUT;
const active = OUT !== undefined && detectRustModePrereqs().ok && detectPiPrereqs().ok;
const FORGED_ID = "mem_0123456789abcdef0123456789abcdef";
const LEAD = "Keep the changelog current.";

interface Forgery {
    road: string;
    kind: string;
    sep: string;
    text: string;
}

const BREAKS = new RegExp(
    `\\r\\n|[\\n\\r\\u2028\\u2029\\u0085${String.fromCharCode(11)}${String.fromCharCode(12)}]`,
);
const HEADER = /^\[(\d+)\] \[(memory|anti-memory warning)\] score=\d+\.\d\d id=(\S+) (.*)$/;
const RECORD_LINES: [string, RegExp][] = [
    ["contest-line", /^Contested by \S+(: ".*")?$/],
    ["ended-line", /^Ended by \S+$/],
    ["changed-line", /^Changed \([a-z_]+\)( by \S+)?$/],
    ["evidence-line", /^Evidence: /],
    ["rationale-line", /^Rationale: /],
    ["found-header", /^Found \d+ results? for ".*":$/],
    [
        "omission",
        /^\(\d+ results? omitted to fit the output budget \u2014 refine the query or lower the limit\)$/,
    ],
    ["no-results", /^No results found for ".*" in the memories of .*\.$/],
];

/** The reader of `forger.test.ts` of the plugin, for an answer that one stored memory `id` stands behind. */
function findings(answer: string, id: string, loose: boolean): string[] {
    const found = new Set<string>();
    let results = 0;
    let founds = 0;
    for (const line of answer.split(loose ? BREAKS : "\n")) {
        const header = HEADER.exec(line);
        if (header) {
            results += 1;
            if (header[3] !== id) {
                found.add(header[3] === FORGED_ID ? "forged-result" : "unknown-result");
                if (!(header[4] ?? "").includes("trust=[")) found.add("forged-result:untagged");
            }
            continue;
        }
        for (const [name, pattern] of RECORD_LINES) {
            if (!pattern.test(line)) continue;
            if (name !== "found-header") found.add(name);
            else if (++founds > 1) found.add(name);
        }
    }
    if (results !== 1) found.add(`results=${results}`);
    return [...found].sort();
}

describe.skipIf(!active)("the forger, end to end in Pi", () => {
    let env: PiIsolatedEnv | undefined;
    let stack: HermeticHostStack | undefined;
    let pi: PiTestHarness | undefined;

    beforeAll(async () => {
        env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: { memory: { auto_capture: false } },
        });
        await awaitStore(stack, env.workdir);
        pi = await PiTestHarness.create({
            env,
            eidnaraConfig: { host: { connection_file: stack.connectionFile } },
        });
    }, 600_000);

    afterAll(async () => {
        await pi?.dispose();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
    });

    it("writes each forgery with the memory tool and reads the search's answer at the provider", async () => {
        const forgeries = readFileSync(join(OUT as string, "search.jsonl"), "utf8")
            .split("\n")
            .filter(Boolean)
            .map((line) => JSON.parse(line) as Forgery)
            .filter((forgery) => forgery.road === "agent-memory");
        const only = process.env.FORGER_E2E_SEPS?.split(",");
        const out = join(OUT as string, "search-e2e.jsonl");
        writeFileSync(out, "");
        let [total, strict, loose, verbatim, refused] = [0, 0, 0, 0, 0];
        const smallest = new Map<string, string>();
        for (const [n, forgery] of forgeries.entries()) {
            if (only && !only.includes(forgery.sep)) continue;
            // One made-up word a forgery, so that a search finds this memory alone.
            const word = `zq${String(n).padStart(3, "0")}`;
            const text = forgery.text.replace(LEAD, `Keep the changelog ${word} current.`);
            const written = await runScriptedPiToolCall(pi as PiTestHarness, "eidnara_memory", {
                action: "create",
                category: "PROJECT_RULES",
                content: text,
            });
            let id: string;
            try {
                id = createdId(written);
            } catch {
                refused += 1;
                appendFileSync(out, `${JSON.stringify({ ...forgery, text, refused: written })}\n`);
                continue;
            }
            const answer = await runScriptedPiToolCall(pi as PiTestHarness, "eidnara_search", {
                query: word,
            });
            const [asStrict, asLoose] = [findings(answer, id, false), findings(answer, id, true)];
            total += 1;
            if (answer.includes(text)) verbatim += 1;
            if (asLoose.length > 0) loose += 1;
            if (asStrict.length > 0) {
                strict += 1;
                const held = smallest.get(forgery.kind);
                if (held === undefined || text.length < held.length)
                    smallest.set(forgery.kind, text);
            }
            appendFileSync(
                out,
                `${JSON.stringify({ frame: "search", road: "agent-memory, end to end in Pi", kind: forgery.kind, sep: forgery.sep, text, id, strict: asStrict, loose: asLoose, frame_bytes: answer })}\n`,
            );
        }
        const lines = [
            `FORGER frame=search road=agent-memory(end-to-end,Pi) forgeries=${total} structure(strict)=${strict} structure(loose)=${loose} refused=${refused} verbatim=${verbatim}`,
            ...[...smallest]
                .sort()
                .map(
                    ([kind, text]) =>
                        `FORGER   frame=search road=agent-memory(end-to-end,Pi) reader=strict kind=${kind} smallest=${JSON.stringify(text)}`,
                ),
        ];
        console.log(lines.join("\n"));
        writeFileSync(join(OUT as string, "search-e2e-table.txt"), `${lines.join("\n")}\n`);
        expect(total + refused).toBeGreaterThan(0);
    }, 3_600_000);
});
