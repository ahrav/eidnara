// Seat h270: one round of the decision. bun round.ts <lane> <port> <K1|K2|K3> <PO|OP>
// K1 a checkout's root; K2 a plain folder with no repository above it; K3 a plain folder inside another project's checkout.
// PO: Pi first, then OpenCode. OP: the reverse. Between every two steps the harness is quit and the daemon stopped.
// s0 (K3 alone) the other project states its own rule at its root; s1 the first harness states the decision;
// s2 the second finds it and corrects it; s3 the first goes on with its session and starts a task that a kill of the
// harness and of the daemon cuts behind the tool's answer; s4 the session is resumed and the task goes on;
// s5 a new session of the first harness asks; s6 (K3 alone) the other project's root is asked what it knows now.
import { rmSync, writeFileSync } from "node:fs";
import { PRE } from "./lib";
import { ask, CONTINUE, CORRECTION, daemon, DECISION, doctor, extractor, gateway, has, type Harness, killDaemon, makeCell, makePlaces, now, open, OTHERS_RULE, peerRecords, type Place, projectOf, QUESTION, S, sent, short, sleep, stop, TASK, waitFor } from "./common";

const [laneName, port, placeArg, direction] = process.argv.slice(2) as [string, string, Place, "PO" | "OP"];
const LATE = process.env.H270_LATE === "1";
const c = makeCell(`${PRE}${LATE ? "l" : "r"}${placeArg}${direction}`, { name: laneName, port: Number(port) }, { kind: "round", place: placeArg, direction });
const places = makePlaces(c);
const place = places[placeArg];
const order: [Harness, Harness] = direction === "PO" ? ["pi", "opencode"] : ["opencode", "pi"];
const hold = `${S}/peer-${laneName}/hold`;
const delay = `${S}/peer-${laneName}/delay`;
rmSync(hold, { force: true });
rmSync(delay, { force: true });
c.out.dir = place;

async function state(harness: Harness, where: string, label: string, text: string, resume?: string, late = false): Promise<string> {
    // Late: capture's answer is held until the harness is quit, so the statement waits to be read.
    if (late) writeFileSync(delay, "600000");
    const session = await open(c, harness, where, label, resume);
    const before = extractor(c, label).length;
    const answer = await session.prompt(text).catch((e) => `FAILED: ${e}`);
    const read = await waitFor(() => extractor(c, label).length > before, 60_000);
    await sleep(2_000);
    const list = await session.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    const status = await session.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
    c.steps.push({ step: label, surface: harness, place: where, at: now(), typed: text, answer, extractorAsked: read, extractor: extractor(c, label).slice(before), requests: sent(c, label), list: short(list, 900), listHas: has(list), statusProject: projectOf(status), status: short(status, 2600), told: [...session.told], session: session.id });
    await session.quit();
    if (late) {
        c.steps.push({ step: `${label} capture held`, at: now(), note: "the scripted model held capture's answer until the harness was quit" });
        rmSync(delay, { force: true });
    }
    c.save();
    return session.id;
}

try {
    if (placeArg === "K3") {
        await state(order[0], `${c.root}/other`, `${c.cell}-s0`, OTHERS_RULE);
        await gateway(c, `${c.cell}-g0`, `${c.root}/other`, "the other project's root, before the round");
        stop(c, "stop 0", place);
    }
    // ---- s1: the first harness states the decision ----
    const first = await state(order[0], place, `${c.cell}-s1`, DECISION, undefined, LATE);
    await gateway(c, `${c.cell}-g1`, place);
    stop(c, "stop 1", place);

    // ---- s2: the second harness finds it behind the restart, and corrects it ----
    let label = `${c.cell}-s2`;
    const h2 = await open(c, order[1], place, label);
    const found = await h2.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
    const status2 = await h2.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
    c.steps.push({ step: `${label} find`, surface: order[1], place, at: now(), typed: QUESTION, answer: short(found, 700), requests: sent(c, label), statusProject: projectOf(status2), status: short(status2, 2600), told: [...h2.told] });
    const before = extractor(c, label).length;
    const said = await h2.prompt(CORRECTION).catch((e) => `FAILED: ${e}`);
    const read = await waitFor(() => extractor(c, label).length > before, 60_000);
    await sleep(2_000);
    const list2 = await h2.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    c.steps.push({ step: `${label} correct`, surface: order[1], place, at: now(), typed: CORRECTION, answer: said, extractorAsked: read, extractor: extractor(c, label).slice(before), list: short(list2, 900), listHas: has(list2), told: [...h2.told], doctor: doctor(c, order[1], place) });
    await h2.quit();
    c.save();
    await gateway(c, `${c.cell}-g2`, place);
    stop(c, "stop 2", place);

    // ---- s3: the first harness goes on with its session; the task is cut behind the tool's answer ----
    label = `${c.cell}-s3`;
    writeFileSync(hold, "600000");
    const h3 = await open(c, order[0], place, label, first);
    h3.start(TASK);
    const heldAt = await waitFor(() => peerRecords(c.lane, label).some((r) => r.caller === "conversation" && r.reply?.kind === "text" && (r.reply.text ?? "").startsWith("TOOL SAID:")), 90_000, 100);
    const beforeCut = sent(c, label);
    h3.kill();
    const killed = killDaemon(c, place);
    await sleep(1_500);
    rmSync(hold, { force: true });
    c.steps.push({ step: `${label} task cut`, surface: order[0], place, at: now(), typed: TASK, resumed: first, heldBehindTheToolAnswer: heldAt, requests: beforeCut, told: [...h3.told], ...killed, statusBehindTheKill: short(daemon(c, "status", place).split("\n").slice(0, 2).join(" | "), 300) });
    c.save();

    // ---- s4: the session is resumed behind the restart; the task goes on ----
    label = `${c.cell}-s4`;
    const h4 = await open(c, order[0], place, label, first);
    const result = await h4.prompt(CONTINUE).catch((e) => `FAILED: ${e}`);
    const status4 = await h4.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
    const list4 = await h4.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    c.steps.push({ step: `${label} task resumed`, surface: order[0], place, at: now(), typed: CONTINUE, resumed: first, result: short(result, 900), resultHas: has(result), requests: sent(c, label), statusProject: projectOf(status4), status: short(status4, 2600), list: short(list4, 900), listHas: has(list4), told: [...h4.told] });
    await h4.quit();
    c.save();
    await gateway(c, `${c.cell}-g4`, place);
    stop(c, "stop 4", place);

    // ---- s5: a new session of the first harness ----
    await ask(c, order[0], place, `${c.cell}-s5`, "a new session of the first harness");
    // What was typed in s5 is read for memory behind its turn; the gateway is asked once more behind that read.
    await waitFor(() => extractor(c, `${c.cell}-s5`).length > 0, 20_000);
    await sleep(3_000);
    await gateway(c, `${c.cell}-g5`, place, "behind the read of what the last session typed");
    if (placeArg === "K3") {
        stop(c, "stop 5", place);
        await ask(c, order[1], `${c.root}/other`, `${c.cell}-s6`, "the other project's root, behind the round");
        await gateway(c, `${c.cell}-g6`, `${c.root}/other`, "the other project's root, behind the round");
    }
    stop(c, "stop last", place);
} catch (error) {
    c.steps.push({ step: "THE ROUND BROKE", at: now(), error: String(error).slice(0, 3000), status: short(daemon(c, "status", place), 600) });
    rmSync(hold, { force: true });
    daemon(c, "stop", place);
}
c.save();
console.log(`${c.cell} done ${now()}`);
process.exit(0);
