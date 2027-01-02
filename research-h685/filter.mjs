// filter.mjs: the same client as filter.pl with STRICT=0, in JavaScript: it reads each answer line with JSON.parse.
// Seat h685 wrote it to see whether what the suite's variations say of a stock JSON library holds beyond Perl.
// usage: node filter.mjs GATEWAY-COMMAND...
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';

const [cmd, ...args] = process.argv.slice(2);
const gateway = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'ignore'] });
const waiting = []; const lines = []; let ended = false;
const wake = () => { while (waiting.length) waiting.shift()(); };
createInterface({ input: gateway.stdout, crlfDelay: Infinity }).on('line', (l) => { lines.push(l); wake(); }).on('close', () => { ended = true; wake(); });
const nextLine = (ms) => new Promise((resolve) => {
  if (lines.length) return resolve(lines.shift());
  if (ended || ms <= 0) return resolve(undefined);
  const timer = setTimeout(() => { const i = waiting.indexOf(done); if (i >= 0) waiting.splice(i, 1); resolve(undefined); }, ms);
  const done = () => { clearTimeout(timer); resolve(lines.length ? lines.shift() : undefined); };
  waiting.push(done);
});
const OUTCOMES = new Set(['complete', 'partial', 'denied', 'unavailable', 'content', 'changed', 'missing', 'reached', 'ended', 'written', 'accepted', 'idle', 'work', 'taken', 'expired']);
const LABELS = new Set(['inferred', 'outdated', 'disputed']);
const word = (w, known, fallback) => (typeof w === 'string' && known.has(w) ? w : fallback);
const pick = (o, names) => Object.fromEntries(names.filter((n) => o[n] !== undefined && o[n] !== null).map((n) => [n, o[n]]));
function clean(op, a) {
  const o = { request_id: a.request_id };
  if (a.refusal !== undefined) { o.refusal = a.refusal; if (op === 'bind' && Array.isArray(a.versions)) o.versions = a.versions; return o; }
  if (op === 'bind') {
    Object.assign(o, { version: a.version, handle: a.handle, scope: { workspace: a.scope.workspace, principal: a.scope.principal } });
    const ops = new Set(['find', 'read', 'reach', 'end', 'write', 'capture', 'select', 'summarize', 'edit']);
    o.capabilities = (a.capabilities ?? []).filter((c) => c && typeof c === 'object' && typeof c.source === 'string' && /^[a-z0-9_]{1,64}$/.test(c.source) && Array.isArray(c.operations))
      .map((c) => ({ source: c.source, operations: c.operations.filter((w) => typeof w === 'string' && ops.has(w)), ...(c.candidates ? { candidates: true } : {}),
        ...(['durable', 'reference', 'transient'].includes(c.retention) ? { retention: c.retention } : {}) }));
    if (Array.isArray(a.unsupported) && a.unsupported.length) o.unsupported = a.unsupported.filter((u) => u && typeof u.operation === 'string' && typeof u.reason === 'string').map((u) => pick(u, ['operation', 'reason']));
  } else if (op === 'find') {
    o.results = a.results.map((r) => ({ ...pick(r, ['source', 'key', 'revision']), ...('label' in r ? { label: word(r.label, LABELS, 'disputed') } : {}),
      ...(r.provenance && typeof r.provenance === 'object' ? { provenance: pick(r.provenance, ['scope', 'author', 'applies_to']) } : {}) }));
    o.sources = a.sources.map((s) => { const w = word(s.outcome, OUTCOMES, 'unavailable'); return { source: s.source, outcome: w, ...(w === 'partial' ? { gap: s.gap } : {}),
      ...(w === 'partial' || w === 'complete' ? { freshness: word(s.freshness, new Set(['current', 'stale']), 'stale') } : {}) }; });
  } else {
    const w = o.outcome = word(a.outcome, OUTCOMES, 'unavailable');
    if (op === 'read' && w === 'content') {
      o.revision = a.revision; o.content = pick(a.content, ['category', 'summary', 'rationale']);
      o.provenance = { ...pick(a.provenance, ['source_kind', 'lineage', 'scope', 'author', 'applies_to']), ...('label' in a.provenance ? { label: word(a.provenance.label, LABELS, 'disputed') } : {}) };
    }
    if ((op === 'read' && w === 'changed') || (op === 'write' && (w === 'written' || w === 'changed'))) Object.assign(o, pick(a, ['key', 'revision']));
    if (op === 'capture' && w === 'work') Object.assign(o, pick(a, ['work_id', 'system', 'prompt', 'max_output_tokens', 'lease_ms']));
  }
  return o;
}
const out = (o) => process.stdout.write(JSON.stringify(o) + '\n');
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  let req; try { req = JSON.parse(line); } catch { req = undefined; }
  const op = req && typeof req === 'object' && !Array.isArray(req) && Object.keys(req).length === 1 ? Object.keys(req)[0] : undefined;
  const body = op ? req[op] : undefined;
  const id = body && typeof body === 'object' && typeof body.request_id === 'string' && body.request_id.length ? body.request_id : undefined;
  if (id === undefined) { out({ refusal: 'malformed_request' }); continue; }
  gateway.stdin.write(line + '\n');
  const deadline = Number.isInteger(body.deadline_ms) ? body.deadline_ms + 250 : undefined;
  const until = Date.now() + (deadline ?? 60000); let answer;
  for (;;) {
    const l = await nextLine(until - Date.now()); if (l === undefined) break;
    let a; try { a = JSON.parse(l); } catch { continue; }                       // a line that does not parse is discarded
    if (a && typeof a === 'object' && !Array.isArray(a) && a.request_id === id) { answer = a; break; }
  }
  if (answer) { try { out(clean(op, answer)); } catch { out({ request_id: id, outcome: 'unavailable' }); } continue; }
  if (deadline !== undefined && ['find', 'read', 'write', 'capture'].includes(op)) {
    out(op === 'find' ? { request_id: id, results: [], sources: (body.sources ?? []).map((source) => ({ source, outcome: 'unavailable' })) } : { request_id: id, outcome: 'unavailable' }); continue;
  }
  break;
}
gateway.stdin.on('error', () => {});
gateway.stdin.end();
if (gateway.exitCode !== null) process.exit(gateway.exitCode === 0 ? 0 : 1);
gateway.on('exit', (code) => process.exit(code === 0 ? 0 : 1));
