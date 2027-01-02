// The walks of seat h676: each is one ordered pair of faults around a write or a deletion, on a scene of its own.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { appendFileSync, rmSync, existsSync, mkdirSync, cpSync } from "node:fs";
import { spawnSync } from "node:child_process";

const SCR = process.env.H676_SCRATCH!;
const OUT = process.env.H676_OUT ?? `${process.env.HOME}/research/outside/h676/rows.jsonl`;
type Row = { walk: string; pair: string; steps: string[]; gap: string; twice: string; back: string; verdict: string; note?: string };
const steps: string[] = [];
const say = (s: string) => { steps.push(s); console.log("   " + s); };

async function withScene(name: string, f: (sc: Scene) => Promise<Omit<Row, "walk" | "steps">>) {
  const root = `${SCR}/w/${name.split("-")[0]}`;
  mkdirSync(`${SCR}/w`, { recursive: true });
  if (existsSync(root)) rmSync(root, { recursive: true, force: true });
  const sc = new Scene(root);
  steps.length = 0;
  console.log(`== ${name}`);
  let row: Row;
  try {
    const r = await f(sc);
    row = { walk: name, steps: [...steps], ...r };
  } catch (e: any) {
    row = { walk: name, pair: "?", steps: [...steps, `threw: ${e?.stack ?? e}`], gap: "?", twice: "?", back: "?", verdict: "ERROR" };
  }
  sc.stop();
  await sc.killAndWait();
  appendFileSync(OUT, JSON.stringify(row) + "\n");
  console.log(`   => ${row.verdict}: gap=${row.gap} twice=${row.twice} back=${row.back}`);
  if (row.verdict === "HOLDS" && !process.env.H676_KEEP) rmSync(root, { recursive: true, force: true });
  return row;
}
const walks: Record<string, () => Promise<Row>> = {};
const walk = (name: string, f: (sc: Scene) => Promise<Omit<Row, "walk" | "steps">>) => { walks[name] = () => withScene(name, f); };

/** Binds a fresh gateway, failing loudly where it is refused. */
async function bound(sc: Scene, name: string, ws: string, o: any = {}) {
  const g = new Gateway(sc, name);
  const b = await g.bind(ws, o);
  if (!g.handle) throw new Error(`bind of ${name} refused: ${JSON.stringify(b)}`);
  return g;
}
const put = (text: string) => ({ put: { content: content(text) } });

// ---- Family B: a write's receipt under a held daemon (timeout, late effect), a lost gateway and a killed daemon.
export { walk, say, bound, put, withScene };
export async function run() {
  const pick = process.argv.slice(2);
  for (const name of Object.keys(walks)) {
    if (pick.length && !pick.some((p) => name.startsWith(p))) continue;
    await walks[name]();
  }
  process.exit(0);
}
