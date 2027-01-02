// The operator's and the daemon's side of a taking-back: an archive of the granted workspace, the user's memory switch,
// and a stop, a start and a restart of the daemon, each under gateways that stand.
// Usage: bun gap2.ts <out dir> <cases, comma separated>
// Cases: archive (needs the data root d1 with ws-big and ws-arch), daemon and switch (a data root d2 of their own)
import { appendFileSync, mkdirSync, writeFileSync, rmSync, existsSync } from "node:fs";
import { Gw, S, BIN, envOf } from "./gw";
import { grantee, bindLine, handleOf, putLine, findLine, holds, stats } from "./wire";

const [out, casesArg] = process.argv.slice(2);
const cases = new Set(casesArg.split(","));
mkdirSync(out, { recursive: true });
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const emit = (name: string, row: object) => appendFileSync(`${out}/${name}.jsonl`, JSON.stringify(row) + "\n");
const r2 = (x: number) => Math.round(x * 1000) / 1000;
const QUERY = "zorvath";
const PAYLOAD = "/data/tsw/checkout/packages/host-linux-x64-gnu";
const DIGEST = "6724958b3a53878e1b0609036e61a43e280c1cff58b47d3617dfd65b127aaf16";

/** Runs `eidnara-host <args>` under `root` and returns its instants, status and output. */
async function host(root: string, args: string[], cfg?: string) {
    const started = performance.now();
    const proc = Bun.spawn([BIN, ...args], { env: envOf(root, cfg), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [stdout, stderr, code] = await Promise.all([
        new Response(proc.stdout as ReadableStream).text(),
        new Response(proc.stderr as ReadableStream).text(),
        proc.exited,
    ]);
    return { started, exited: performance.now(), code, stdout: stdout.trim(), stderr: stderr.trim() };
}

interface Ask {
    who: string;
    sent: number;
    answered: number;
    holds: boolean;
    outcome: string;
}

/** Asks `gw` one Find after another until `stop()` holds, and records each. */
async function asker(who: string, gw: Gw, handle: string, source: string, stop: () => boolean, rows: Ask[], pauseMs = 0) {
    while (!stop() && !gw.ended) {
        const have = gw.answers.length;
        const w = gw.send([findLine(handle, QUERY, [source])]);
        if (!(await gw.until(have + 1, 20000))) {
            rows.push({ who, sent: w.before, answered: NaN, holds: false, outcome: gw.ended ? "output ended" : "no answer in 20 s" });
            break;
        }
        const a = gw.answers[have];
        const outcome = a.json?.sources?.find((s: any) => s.source === source)?.outcome ?? a.json?.refusal ?? "none";
        rows.push({ who, sent: w.before, answered: a.at, holds: holds(a, source), outcome });
        if (pauseMs) await sleep(pauseMs);
    }
}

/** Where the asks stand against an act that began at `from` and ended at `to`. */
function against(rows: Ask[], from: number, to: number) {
    const of = (f: (a: Ask) => boolean) => rows.filter(f);
    const before = of((a) => a.answered <= from);
    const under = of((a) => a.sent < to && a.answered > from);
    const behind = of((a) => a.sent >= to);
    const firstDry = rows.find((a) => !a.holds && a.sent >= from);
    const lastHeld = [...rows].reverse().find((a) => a.holds);
    return {
        asked_before_the_act: before.length,
        holding_before: before.filter((a) => a.holds).length,
        under_way_during_the_act: under.length,
        under_way_holding: under.filter((a) => a.holds).length,
        under_way_not_holding: under
            .filter((a) => !a.holds)
            .slice(0, 4)
            .map((a) => ({ sent: r2(a.sent - from), answered: r2(a.answered - from), outcome: a.outcome })),
        under_way_last_holding: under
            .filter((a) => a.holds)
            .slice(-1)
            .map((a) => ({ sent: r2(a.sent - from), answered: r2(a.answered - from), sent_behind_act_end: r2(a.sent - to), answered_behind_act_end: r2(a.answered - to) })),
        written_behind_the_act: behind.length,
        written_behind_and_holding: behind.filter((a) => a.holds).length,
        behind_outcomes: [...new Set(behind.map((a) => a.outcome))],
        last_holding_answer_ms_behind_act_start: lastHeld ? r2(lastHeld.answered - from) : null,
        last_holding_answer_ms_behind_act_end: lastHeld ? r2(lastHeld.answered - to) : null,
        first_answer_without_records_sent_ms_behind_act_end: firstDry ? r2(firstDry.sent - to) : null,
    };
}

async function archive(root: string, ws: string, reps: number) {
    for (let rep = 0; rep < reps; rep++) {
        const viaAlias = await grantee(root, { own: "ws-bob", granted: ws, principal: "bob", tag: "arch-alias" });
        const direct = new Gw(root, { tag: "arch-direct" });
        const dh = handleOf(await direct.ask(bindLine({ workspace: ws, principal: "carol", versions: [2] })));
        let stop = false;
        const rowsA: Ask[] = [];
        const rowsD: Ask[] = [];
        const loops = Promise.all([
            asker("alias", viaAlias.gw, viaAlias.handle, viaAlias.alias, () => stop, rowsA),
            asker("own", direct, dh, "memory", () => stop, rowsD),
        ]);
        await sleep(700);
        const act = await host(root, ["workspace", "archive", "--workspace", ws, "--operator", "h588"]);
        await sleep(1500);
        const back = await host(root, ["workspace", "restore", "--workspace", ws, "--operator", "h588"]);
        await sleep(1200);
        stop = true;
        await loops;
        const served = (rows: Ask[]) => {
            const after = rows.filter((a) => a.sent >= back.exited);
            const firstHeld = rows.find((a) => a.holds && a.sent >= back.started);
            return {
                written_behind_the_restore: after.length,
                holding_behind_the_restore: after.filter((a) => a.holds).length,
                first_holding_sent_ms_behind_restore_end: firstHeld ? r2(firstHeld.sent - back.exited) : null,
            };
        };
        emit("archive", {
            rep,
            ws,
            archive: { ms: r2(act.exited - act.started), code: act.code, stdout: act.stdout, stderr: act.stderr },
            restore: { ms: r2(back.exited - back.started), code: back.code, stdout: back.stdout, stderr: back.stderr },
            alias: { finds: rowsA.length, ...against(rowsA.filter((a) => a.sent < back.started), act.started, act.exited), ...served(rowsA) },
            own: { finds: rowsD.length, ...against(rowsD.filter((a) => a.sent < back.started), act.started, act.exited), ...served(rowsD) },
        });
        for (const g of [viaAlias.gw, direct]) {
            g.closeInput();
            await g.exit(30000);
        }
    }
}

const D2 = `${S}/d2`;
const CFG2 = `${S}/cfg2`;

async function startDaemon(first: boolean) {
    const args = first ? ["start", "--payload-dir", PAYLOAD, "--payload-manifest-digest", DIGEST] : ["start"];
    return await host(D2, args, CFG2);
}

async function seedSmall(ws: string) {
    const gw = new Gw(D2, { tag: "seed-d2", cfg: CFG2 });
    let handle = "";
    for (let attempt = 0; attempt < 60; attempt++) {
        const bound = await gw.ask(bindLine({ workspace: ws, principal: "alice", operations: ["find", "read", "write"] }));
        if (bound.json?.handle) {
            handle = bound.json.handle;
            break;
        }
        await sleep(500);
    }
    const out: string[] = [];
    for (let i = 0; i < 3; i++) {
        for (let attempt = 0; attempt < 40; attempt++) {
            const a = await gw.ask(putLine(handle, `d2-${ws}-${i}`, `zorvath d2-${i}: the team's staging password rotation is ninety days`));
            out.push(a.json?.outcome);
            if (a.json?.outcome === "written") break;
            await sleep(500);
        }
    }
    gw.closeInput();
    await gw.exit();
    return out;
}

/** A daemon that is stopped, started anew and restarted under a gateway that stands. */
async function daemon(reps: number) {
    for (let rep = 0; rep < reps; rep++) {
        // 1: stopped under an idle gateway; the gateway's next Find.
        const idle = await grantee(D2, { own: "ws-bob", granted: "ws-h", principal: "bob", tag: "d2-idle" });
        const warm = await idle.gw.ask(findLine(idle.handle, QUERY, [idle.alias]));
        const stop = await host(D2, ["stop"], CFG2);
        await sleep(2000);
        const aliveIdle = idle.gw.exitAt === 0;
        const start = await startDaemon(false);
        await sleep(1000);
        const aliveBehindStart = idle.gw.exitAt === 0;
        const have = idle.gw.answers.length;
        const w = idle.gw.send([findLine(idle.handle, QUERY, [idle.alias], "behind-the-restart")]);
        await idle.gw.until(have + 1, 20000);
        const late = idle.gw.answers[have];
        const exit = await idle.gw.exit(20000);
        // 2: a new gateway binds and reaches again.
        let fresh: any = null;
        for (let attempt = 0; attempt < 40 && !fresh; attempt++) {
            try {
                const again = await grantee(D2, { own: "ws-bob", granted: "ws-h", principal: "bob", tag: "d2-again" });
                const f = await again.gw.ask(findLine(again.handle, QUERY, [again.alias]));
                if (f.json?.sources?.[0]?.outcome === "complete") fresh = { holds: holds(f, again.alias), attempt };
                again.gw.closeInput();
                await again.gw.exit();
            } catch (error) {
                await sleep(500);
            }
            if (!fresh) await sleep(250);
        }
        // 3: restarted under a gateway that asks one Find after another.
        const busy = await grantee(D2, { own: "ws-bob", granted: "ws-h", principal: "bob", tag: "d2-busy" });
        const rows: Ask[] = [];
        let halt = false;
        const loop = asker("alias", busy.gw, busy.handle, busy.alias, () => halt, rows, 2);
        await sleep(300);
        const restart = await host(D2, ["restart"], CFG2);
        await sleep(1500);
        halt = true;
        await loop;
        const busyExit = await busy.gw.exit(20000);
        emit("daemon", {
            rep,
            warm_holds: holds(warm, idle.alias),
            stop: { ms: r2(stop.exited - stop.started), code: stop.code, stdout: stop.stdout.slice(0, 200) },
            idle_gateway_alive_2s_behind_stop: aliveIdle,
            start: { ms: r2(start.exited - start.started), code: start.code, state: JSON.parse(start.stdout || "{}").state },
            idle_gateway_alive_1s_behind_new_daemon: aliveBehindStart,
            find_behind_the_restart: late ? { line: late.line.slice(0, 300), ms: r2(late.at - w.before) } : null,
            idle_gateway_exit: exit,
            idle_gateway_exit_ms_behind_find: r2(idle.gw.exitAt - w.before),
            idle_gateway_log_tail: idle.gw.log().slice(-3),
            new_gateway_behind_restart: fresh,
            restart: { ms: r2(restart.exited - restart.started), code: restart.code, state: JSON.parse(restart.stdout || "{}").state },
            busy: against(rows, restart.started, restart.exited),
            busy_last_rows: rows.slice(-3).map((a) => ({ sent: r2(a.sent - restart.started), answered: r2(a.answered - restart.started), holds: a.holds, outcome: a.outcome })),
            busy_gateway_exit: busyExit,
            busy_gateway_exit_ms_behind_restart_start: r2(busy.gw.exitAt - restart.started),
            busy_gateway_log_tail: busy.gw.log().slice(-3),
        });
    }
}

/** The user's memory switch, turned off under a gateway that stands. */
async function memorySwitch(observeMs: number) {
    const file = `${CFG2}/eidnara/eidnara.jsonc`;
    mkdirSync(`${CFG2}/eidnara`, { recursive: true });
    if (existsSync(file)) rmSync(file);
    await sleep(1500);
    const standing = await grantee(D2, { own: "ws-bob", granted: "ws-h", principal: "bob", tag: "sw-standing" });
    const direct = new Gw(D2, { tag: "sw-direct", cfg: CFG2 });
    const dh = handleOf(await direct.ask(bindLine({ workspace: "ws-h", principal: "carol" })));
    const rowsA: Ask[] = [];
    const rowsD: Ask[] = [];
    let halt = false;
    const loops = Promise.all([
        asker("alias", standing.gw, standing.handle, standing.alias, () => halt, rowsA, 20),
        asker("own", direct, dh, "memory", () => halt, rowsD, 20),
    ]);
    await sleep(500);
    const off = performance.now();
    writeFileSync(file, '{ "memory": { "enabled": false } }\n');
    const written = performance.now();
    await sleep(observeMs);
    // A gateway bound and reached behind the switch.
    const late = await grantee(D2, { own: "ws-bob", granted: "ws-h", principal: "bob", tag: "sw-late" });
    const lateFind = await late.gw.ask(findLine(late.handle, QUERY, [late.alias]));
    const lateDirect = new Gw(D2, { tag: "sw-late-direct", cfg: CFG2 });
    const ldh = handleOf(await lateDirect.ask(bindLine({ workspace: "ws-h", principal: "carol" })));
    const lateOwn = await lateDirect.ask(findLine(ldh, QUERY, ["memory"]));
    halt = true;
    await loops;
    emit("switch", {
        observed_ms: observeMs,
        file_write_ms: r2(written - off),
        standing_alias: against(rowsA, off, written),
        standing_own: against(rowsD, off, written),
        bound_behind_the_switch_alias: { holds: holds(lateFind, late.alias), line: lateFind.line.slice(0, 200) },
        bound_behind_the_switch_own: { holds: holds(lateOwn, "memory"), line: lateOwn.line.slice(0, 200) },
    });
    rmSync(file);
    for (const g of [standing.gw, direct, late.gw, lateDirect]) {
        g.closeInput();
        await g.exit(30000);
    }
}

if (cases.has("archive")) {
    await archive(`${S}/d1`, "ws-arch", 10);
    await archive(`${S}/d1`, "ws-big", 10);
}
if (cases.has("daemon") || cases.has("switch")) {
    if (!existsSync(D2)) {
        mkdirSync(D2, { mode: 0o700 });
        mkdirSync(CFG2, { mode: 0o700 });
        const first = await startDaemon(true);
        console.log("d2 start:", first.code, first.stdout.slice(0, 160), first.stderr.slice(0, 300));
        console.log("d2 seed:", JSON.stringify(await seedSmall("ws-h")));
    }
    if (cases.has("daemon")) await daemon(Number(process.env.H588_REPS ?? 5));
    if (cases.has("switch")) await memorySwitch(10000);
}
console.log("done", [...cases].join(","));
