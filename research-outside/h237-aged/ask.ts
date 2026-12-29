// Seat h237 (outside, explore, system): the forty questions, asked of one project through each road.
//
//   H237_ROOT=<a root that age.ts built> H237_INST=<install> [H237_LABEL=tip] bun ask.ts
//
// A question is a current fact's subject ("valtren gauge"); one current fact answers it. For each road and question
// it keeps what the model or the host was sent, word for word (<root>/out/ask-<label>-sent.jsonl), and sorts it by
// the value tokens it holds: the current value alone, the current value beside an older or contradicting one, an
// older one alone, or nothing. <root>/out/ask-<label>.json holds the sorted rows with bytes and milliseconds.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Current, Plan } from "./plan";
import { blockOf, cli, DATA, figures, Gateway, host, note, openOc, openPi, OUT, record, sent, type Session, sessionDrained, shutdown, startDaemon, stopDaemon } from "./rig";

const LABEL = process.env.H237_LABEL ?? "tip";
const ledger = JSON.parse(readFileSync(join(OUT, "ledger.json"), "utf8")) as { kind: string; plan: Plan; texts: { n: number; who: string; text: string }[] };
const facts = ledger.plan.current;
type Class = "current" | "both" | "old" | "nothing";
interface Row {
    road: string;
    fact: number;
    kind: string;
    cls: Class;
    /** The class of the first result alone, on a road that ranks. */
    top?: Class;
    bytes: number;
    ms: number;
    /** Where each older value that was sent came from: `superseded` (an earlier value of the chain) or the contradiction's road. */
    olds: string[];
}
const out: Row[] = [];
const SENT = `ask-${LABEL}-sent.jsonl`;
function sort(fact: Current, text: string): { cls: Class; olds: string[] } {
    const current = text.includes(fact.values.at(-1) as string);
    const olds = [
        ...fact.values.slice(0, -1).filter((value) => text.includes(value)).map(() => "superseded"),
        ...fact.contradictions.filter(({ value }) => text.includes(value)).map(({ how }) => how),
    ];
    return { cls: current ? (olds.length > 0 ? "both" : "current") : olds.length > 0 ? "old" : "nothing", olds };
}
function keep(road: string, fact: Current, text: string, ms: number, first?: string): void {
    const { cls, olds } = sort(fact, text);
    out.push({ road, fact: fact.i, kind: fact.kind, cls, ...(first === undefined ? {} : { top: sort(fact, first).cls }), bytes: Buffer.byteLength(text), ms: Math.round(ms * 100) / 100, olds });
    record(SENT, { road, fact: fact.i, subject: fact.subject, current: fact.values.at(-1), cls, text });
}
const DAEMON_LOG = join(DATA, ".eidnara-coordination/eidnara.log");
/** The daemon's own time of a session's first pass, in ms, from its log. */
function passMs(session: string): number {
    if (!existsSync(DAEMON_LOG)) return -1;
    const line = readFileSync(DAEMON_LOG, "utf8").split("\n").find((entry) => entry.includes(`eidnara-pass-timing session=${session} `));
    return Number(/ total=([0-9.]+)/.exec(line ?? "")?.[1] ?? "-1");
}
/** The block of a new session's first request, three sessions over; each fact is sorted by the first session's block. */
async function block(road: string, open: () => Promise<Session>): Promise<void> {
    const blocks: string[] = [];
    const ms: number[] = [];
    const pass: number[] = [];
    const request: number[] = [];
    for (let n = 0; n < 3; n += 1) {
        const session = await open();
        const t = performance.now();
        await session.prompt("Good morning.");
        ms.push(performance.now() - t);
        const first = sent.at(-1);
        blocks.push(blockOf(`${first?.system}\n${first?.messages}`));
        request.push(first?.bytes ?? 0);
        await sessionDrained(session.id, 20_000);
        pass.push(passMs(session.id));
        await session.quit().catch(() => undefined);
    }
    const median = (values: number[]): number => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)] as number;
    const text = blocks[0] as string;
    record(SENT, { road, block: text, blocks_equal: blocks.every((other) => other === text), block_bytes: Buffer.byteLength(text), request_bytes: request, first_prompt_ms: ms, daemon_pass_ms: pass });
    note(`${road}: block ${Buffer.byteLength(text)} bytes, lines ${text.split("\n").length}, first prompt ${ms.map((value) => Math.round(value)).join("/")} ms, daemon pass ${pass.join("/")} ms, equal ${blocks.every((other) => other === text)}`);
    for (const fact of facts) {
        const { cls, olds } = sort(fact, text);
        out.push({ road, fact: fact.i, kind: fact.kind, cls, bytes: Buffer.byteLength(text), ms: Math.round(median(ms) * 100) / 100, olds });
    }
}
/** The first result of a search answer of the tool: the text up to the second result's head. */
const firstResult = (text: string): string => text.split(/\n\[2\] /)[0] ?? text;
async function search(road: string, open: () => Promise<Session>): Promise<void> {
    const session = await open();
    await session.prompt("Good morning.");
    for (const fact of facts) {
        // H237_QUIET=1: each search waits until capture has read the session's own earlier messages, so no commit lands under it.
        if (process.env.H237_QUIET === "1") await sessionDrained(session.id, 15_000);
        const answer = await session.tool("eidnara_search", { query: fact.subject });
        keep(road, fact, answer?.text ?? "", answer?.ms ?? -1, firstResult(answer?.text ?? ""));
    }
    await session.quit().catch(() => undefined);
}
/** The person's list for the subject's words, and the memory tool's `get` of every id the list shows. */
async function listAndGet(open: () => Promise<Session>): Promise<void> {
    const session = await open();
    await session.prompt("Good morning.");
    for (const fact of facts) {
        const t = performance.now();
        const list = await session.command("eidnara-memory-mark", `list ${fact.subject}`);
        keep("pi_list", fact, list, performance.now() - t);
        const ids = [...new Set(list.match(/mem_[0-9a-f]{32}/g) ?? [])].slice(0, 20);
        const got = ids.length > 0 ? await session.tool("eidnara_memory", { action: "get", objectIds: ids }) : undefined;
        keep("pi_get", fact, got?.text ?? "", got?.ms ?? 0);
    }
    await session.quit().catch(() => undefined);
}
/** A Find with a limit of three and a Read of each result, as a host with tool access alone asks. */
async function gateway(road: string, versions: number[]): Promise<void> {
    const bound = new Gateway();
    const binding = await bound.bind(versions);
    record(SENT, { road, binding });
    for (const fact of facts) {
        const found = await bound.find(fact.subject, 3);
        let ms = found.ms;
        const lines = [found.line];
        let first: string | undefined;
        for (const result of (found.answer.results ?? []) as { source: string; key: string; revision: number }[]) {
            let read = await bound.read(result);
            ms += read.ms;
            // A `changed` answer names the newer key and revision: followed, as the contract has it, at most three times.
            for (let follow = 0; follow < 3 && read.answer.outcome === "changed"; follow += 1) {
                lines.push(read.line);
                read = await bound.read({ source: result.source, key: String(read.answer.key ?? result.key), revision: Number(read.answer.revision) });
                ms += read.ms;
            }
            lines.push(read.line);
            first ??= read.line;
        }
        keep(road, fact, lines.join("\n"), ms, first ?? "");
    }
    await bound.close();
}
/** The control: a keyword search of the seat's own over every text that was typed or written, newest first among equals. */
function control(): void {
    const texts = ledger.texts;
    for (const fact of facts) {
        const t = performance.now();
        const terms = [...new Set(fact.subject.toLowerCase().split(/\s+/).filter((term) => term.length >= 2))];
        const ranked = texts
            .map((entry) => ({ entry, hits: terms.filter((term) => entry.text.toLowerCase().includes(term)).length }))
            .filter(({ hits }) => hits > 0)
            .sort((a, b) => b.hits - a.hits || b.entry.n - a.entry.n)
            .slice(0, 3)
            .map(({ entry }) => entry.text);
        keep("keyword_control", fact, ranked.join("\n"), performance.now() - t, ranked[0] ?? "");
    }
}

try {
    note(`asking ${ledger.kind} (${LABEL}): ${facts.length} questions`);
    await startDaemon("ask");
    // H237_ADMIT names a directory with the two admission records of the search index (the repository's test-only
    // generator writes them): they are installed, and the roads are asked once the index is current.
    const records = process.env.H237_ADMIT;
    if (records) {
        const installed = host("install-search-admission", join(records, "runtime-manifest.json"), join(records, "campaign-evidence.json"));
        note(`install-search-admission: exit ${installed.status} ${installed.out.trim()} ${installed.err.trim().slice(0, 300)}`);
        const current = async (label: string): Promise<void> => {
            const t = performance.now();
            let last = "";
            while (performance.now() - t < 600_000) {
                last = host("search", "status").out.trim();
                try {
                    const status = JSON.parse(last) as { admission?: { state?: string }; record?: { state?: string } };
                    if (status.admission?.state === "admitted" && status.record?.state === "current") break;
                } catch {
                    // no status yet
                }
                await Bun.sleep(500);
            }
            note(`${label}: ${Math.round(performance.now() - t)} ms; search status ${last}`);
        };
        await current("the search index is current behind the admission");
        if (process.env.H237_REBUILD === "1") {
            const rebuild = host("search", "rebuild");
            note(`search rebuild: exit ${rebuild.status} in ${rebuild.ms} ms: ${rebuild.out.trim()} ${rebuild.err.trim().slice(0, 300)}`);
            await current("the search index is current behind the rebuild");
        }
        // The dense lane fills behind the index: the roads are asked once a search no longer says that it is degraded.
        const probe = await openPi(0);
        await probe.prompt("Good morning.");
        const t = performance.now();
        let head = "";
        while (performance.now() - t < 300_000) {
            head = ((await probe.tool("eidnara_search", { query: `gauge ${Math.round(performance.now())}` }))?.text ?? "").split("\n")[0] ?? "";
            // A lexical lane that stops at its accepted bound is degraded for good on a large project: only the dense lane is waited for.
            if (!head.includes("dense") && !head.includes("unavailable")) break;
            await Bun.sleep(2_000);
        }
        note(`a search's first line ${Math.round(performance.now() - t)} ms behind the index: ${head.slice(0, 200)}`);
        await probe.quit().catch(() => undefined);
    }
    const roads = (process.env.H237_ROADS ?? "pi_block,oc_block,pi_search,oc_search,list_get,gateway,gateway_v2,control").split(",");
    const run = async (name: string, work: () => Promise<void> | void): Promise<void> => {
        if (!roads.includes(name)) return;
        const t = performance.now();
        try {
            await work();
        } catch (error) {
            note(`road ${name} failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
        }
        note(`road ${name} done in ${Math.round(performance.now() - t)} ms`);
    };
    await run("pi_block", () => block("pi_block", () => openPi(0)));
    await run("oc_block", () => block("oc_block", () => openOc()));
    await run("pi_search", () => search("pi_search", () => openPi(0)));
    await run("oc_search", () => search("oc_search", () => openOc()));
    await run("list_get", () => listAndGet(() => openPi(0)));
    await run("gateway", () => gateway("gateway_find_read", [1]));
    await run("gateway_v2", () => gateway("gateway_find_read_v2", [2]));
    await run("control", control);
    const f = figures();
    const status = cli("daemon", "status").out;
    const doctor = cli("doctor", "--harness", "pi");
    const searchStatus = host("search", "status").out;
    writeFileSync(
        join(OUT, `ask-${LABEL}.json`),
        JSON.stringify({ kind: ledger.kind, label: LABEL, rows: out, figures: f, status, doctor: `${doctor.out}\n${doctor.err}`, search_status: searchStatus }, null, 1),
    );
    note(`asked: ${out.length} rows`);
} catch (error) {
    note(`asking ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("ask end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
