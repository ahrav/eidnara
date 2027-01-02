// Seat h677: grow one data root by phases through the product's own doors (gateway capture, write, refer; workspace erase-record).
// usage: bun run build.ts <root> <projects dir> <person: alice|bob|carol...> <wave letter> <scale> <parallel> [nows]
import { mkdirSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway, hostCmd, median } from "./lib";
import { Wire } from "./wire";
import { PROJECTS, weights, rng, hash, tag, statementText, chatText, scriptedModel, word } from "./gen";

const [root, projDir, person, wave, scaleText, parText, nows] = process.argv.slice(2);
const scale = Number(scaleText);
const par = Number(parText);
const who = wave; // the letter inside every tag of this wave
const statePath = `${root}.state.json`;
const state: any = existsSync(statePath) ? JSON.parse(readFileSync(statePath, "utf8")) : { waves: {} };
const stats = { sessions: 0, offers: 0, offerNotAccepted: 0, pieces: 0, taken: 0, notTaken: 0, idleFirst: 0, statements: 0, replaced: 0, unreplaced: 0, erased: 0, eraseFailed: 0, wsPut: 0, wsCorrect: 0, wsRetire: 0, refer: 0, referRetire: 0, other: {} as Record<string, number> };
const cycleMs: number[] = [];
const workMs: number[] = [];
const promptBytes: number[] = [];
const note = (k: string) => { stats.other[k] = (stats.other[k] ?? 0) + 1; };
const dirOf = (p: number) => `${projDir}/proj-${String(p).padStart(2, "0")}`;
const wsOf = (p: number) => `proj-${String(p).padStart(2, "0")}`;

function plan(p: number) {
  const w = weights[p - 1];
  const nSess = Math.max(1, Math.round(2500 * scale * w));
  const nStmt = Math.round(1200 * scale * w);
  const r = rng(hash(`plan/${who}/${p}`));
  const corrected: { idx: number; chain: number }[] = [];
  const deleted: number[] = [];
  for (let idx = 0; idx < nStmt; idx++) {
    const x = r();
    if (idx % 3 === 0) {
      const y = r();
      corrected.push({ idx, chain: y < 0.75 ? 1 : y < 0.93 ? 2 : y < 0.98 ? 4 : 10 });
    } else if (idx % 10 === 1) deleted.push(idx);
  }
  // Events in order: every rule, then the corrections take by take.
  const events: { kind: "rule" | "corr"; idx: number; take: number }[] = [];
  for (let idx = 0; idx < nStmt; idx++) events.push({ kind: "rule", idx, take: 0 });
  const maxChain = Math.max(0, ...corrected.map((c) => c.chain));
  for (let take = 1; take <= maxChain; take++) for (const c of corrected) if (c.chain >= take) events.push({ kind: "corr", idx: c.idx, take });
  return { nSess, nStmt, corrected, deleted, events };
}

async function session(p: number, n: number, texts: string[]) {
  const r = rng(hash(`sess/${who}/${p}/${n}`));
  const g = new Gateway(root);
  try {
    await g.bind(wsOf(p), person, { directory: dirOf(p), existing_project: true, host_session: `s-${who}-${p}-${n}` });
    const user = [chatText(r, 200), texts[0] ?? chatText(r, 250), texts[1] ?? chatText(r, 250), texts[2] ?? chatText(r, 150)];
    const parts = [
      { id: "m1", by: "user", text: user[0] }, { id: "m2", by: "assistant", text: "I looked at it: " + chatText(r, 400) }, { id: "m3", by: "tool", text: "output: " + chatText(r, 1500) },
      { id: "m4", by: "user", text: user[1] }, { id: "m5", by: "assistant", text: "Done. " + chatText(r, 350) },
      { id: "m6", by: "user", text: user[2] }, { id: "m7", by: "assistant", text: "Noted. " + chatText(r, 300) }, { id: "m8", by: "tool", text: "output: " + chatText(r, 1200) },
      { id: "m9", by: "user", text: user[3] }, { id: "m10", by: "assistant", text: "All set. " + chatText(r, 200) },
    ];
    const t0 = performance.now();
    const o = await g.send("capture", { deadline_ms: 5000, offer: { parts } });
    stats.offers++;
    if (o.outcome !== "accepted") { stats.offerNotAccepted++; note(`offer:${o.outcome ?? o.refusal}`); }
    for (let i = 0; i < 6; i++) {
      const w = await g.timed("capture", { deadline_ms: 5000, work: {} });
      if (w.answer.outcome !== "work") { if (i === 0) { stats.idleFirst++; note(`work0:${w.answer.outcome ?? w.answer.refusal}`); } break; }
      stats.pieces++;
      workMs.push(w.ms);
      promptBytes.push(w.answer.prompt.length);
      const output = scriptedModel(w.answer.prompt, stats);
      const res = await g.send("capture", { deadline_ms: 5000, result: { work_id: w.answer.work_id, output } });
      if (res.outcome === "taken") stats.taken++; else { stats.notTaken++; note(`result:${res.outcome ?? res.refusal}`); }
    }
    cycleMs.push(performance.now() - t0);
    stats.sessions++;
  } finally { await g.close(); }
}

async function project(p: number) {
  const { nSess, nStmt, corrected, deleted, events } = plan(p);
  mkdirSync(dirOf(p), { recursive: true });
  // A session of the harness opens the project first.
  const identity = { project_root: dirOf(p), harness: "pi", session: `pi-${who}-${p}-open`, principal: person };
  const wire = await Wire.connect(root, identity);
  await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false });
  await wire.close();
  // Sessions: the events go to the sessions in order, at most three to a session.
  const perSession = Math.max(1, Math.min(3, Math.ceil(events.length / nSess)));
  let at = 0;
  for (let n = 0; n < nSess; n++) {
    const texts: string[] = [];
    const share = Math.round(((n + 1) * events.length) / nSess) - at;
    for (let k = 0; k < Math.min(perSession, share) && at < events.length; k++, at++) {
      const e = events[at];
      texts.push(statementText(who, p, e.idx, e.take));
    }
    await session(p, n, texts);
  }
  let spill = 0;
  while (at < events.length) {
    const texts: string[] = [];
    for (let k = 0; k < 3 && at < events.length; k++, at++) texts.push(statementText(who, p, events[at].idx, events[at].take));
    await session(p, nSess + spill++, texts);
  }
  // The workspace's own records, the references, the deletions: on one binding of the person.
  const g = new Gateway(root);
  await g.bind(wsOf(p), person, { directory: dirOf(p), existing_project: true, host_session: `s-${who}-${p}-tools` });
  if (nows !== "nows") {
    const nW = Math.round(600 * scale * weights[p - 1]);
    const held: { key: string; revision: number }[] = [];
    for (let idx = 0; idx < nW; idx++) {
      const a = await g.write(`w-${who}-${p}-${idx}`, { put: { content: { category: "PROJECT_RULES", summary: statementText("w", p, idx, 0).replace(/^Rule /, "Note "), rationale: "" } } });
      if (a.answer.outcome === "written") { stats.wsPut++; held.push({ key: a.answer.key, revision: a.answer.revision }); } else { note(`wsput:${a.answer.outcome ?? a.answer.refusal}`); held.push({ key: "", revision: 0 }); }
    }
    for (let idx = 0; idx < nW; idx++) {
      if (!held[idx].key) continue;
      if (idx % 3 === 0) {
        const chain = idx % 30 === 0 ? 4 : 1;
        for (let take = 1; take <= chain; take++) {
          const a = await g.write(`wc-${who}-${p}-${idx}-${take}`, { correct: { key: held[idx].key, revision: held[idx].revision, content: { category: "PROJECT_RULES", summary: statementText("w", p, idx, take).replace(/^Correction for /, "Note corrected "), rationale: "" } } });
          if (a.answer.outcome === "written") { stats.wsCorrect++; held[idx].revision = a.answer.revision; } else note(`wscorrect:${a.answer.outcome ?? a.answer.refusal}`);
        }
      } else if (idx % 10 === 1) {
        const a = await g.write(`wr-${who}-${p}-${idx}`, { retire: { key: held[idx].key, revision: held[idx].revision } });
        if (a.answer.outcome === "written") stats.wsRetire++; else note(`wsretire:${a.answer.outcome ?? a.answer.refusal}`);
      }
    }
  }
  const nRef = Math.round(3000 * scale * weights[p - 1]);
  for (let n = 0; n < nRef; n++) {
    const r = rng(hash(`ref/${who}/${p}/${n}`));
    const fields = [`${word(Math.floor(r() * 3000), 3)} ${word(Math.floor(r() * 3000), 3)} ${r() < 0.25 ? "deploy" : "plan"}`, `team ${word(p, 2)}`];
    const a = await g.write(`ref-${who}-${p}-${n}`, { refer: { key: `docs/pj${p}/${who}-${n}`, revision: 1 + (n % 7), order: n + 1, fields } }, "host_references");
    if (a.answer.outcome === "written") stats.refer++; else note(`refer:${a.answer.outcome ?? a.answer.refusal}`);
    if (n % 10 === 9) {
      const b = await g.write(`refr-${who}-${p}-${n}`, { retire: { key: `docs/pj${p}/${who}-${n}`, revision: 1 + (n % 7), order: n + 1 } }, "host_references");
      if (b.answer.outcome === "written") stats.referRetire++; else note(`referretire:${b.answer.outcome ?? b.answer.refusal}`);
    }
  }
  // Deletions of the person's own statements: find the key by the tag, then the documented erase.
  for (const idx of deleted) {
    const f = await g.find(tag(who, p, idx), 5);
    const hit = (f.answer.results ?? [])[0];
    if (!hit) { note("erase:notfound"); continue; }
    const e = await hostCmd(root, ["workspace", "erase-record", "--workspace", "any", "--directory", dirOf(p), "--key", hit.key, "--operator", "h677", "--principal", person]);
    if (e.code === 0) stats.erased++; else { stats.eraseFailed++; note(`erase:${(e.out + e.err).trim().slice(0, 80)}`); }
  }
  await g.close();
  return { p, nSess, nStmt, corrected: corrected.length, deleted: deleted.length, events: events.length };
}

const t0 = performance.now();
const only = (process.env.ONLY ?? "").split(",").filter(Boolean).map(Number);
const queue = Array.from({ length: PROJECTS }, (_, i) => i + 1).filter((p) => only.length === 0 || only.includes(p));
const done: any[] = [];
await Promise.all(Array.from({ length: par }, async () => {
  for (;;) {
    const p = queue.shift();
    if (p === undefined) return;
    done.push(await project(p));
  }
}));
const secs = (performance.now() - t0) / 1000;
const first = cycleMs.slice(0, 50), last = cycleMs.slice(-50);
state.waves[`${person}/${wave}`] = { scale, stats, secs: Math.round(secs), projects: done.sort((a, b) => a.p - b.p), cycleMedianMs: { first50: median(first), last50: median(last), all: median(cycleMs) }, workMedianMs: median(workMs), promptBytes: { max: Math.max(0, ...promptBytes), median: median(promptBytes) } };
writeFileSync(statePath, JSON.stringify(state, null, 1));
console.log(JSON.stringify({ wave: `${person}/${wave}`, secs: Math.round(secs), stats, cycleMedianMs: state.waves[`${person}/${wave}`].cycleMedianMs, workMedianMs: median(workMs), promptBytes: state.waves[`${person}/${wave}`].promptBytes }));
