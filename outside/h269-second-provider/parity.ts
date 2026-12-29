// Runs the second provider's project root against the vectors of crates/portable-gateway/tests/fixtures/root-parity.json.
import { mkdirSync, writeFileSync, symlinkSync, readFileSync, realpathSync } from "node:fs";
import * as path from "node:path";
const [fixture, scratch, ...mut] = process.argv.slice(2);
const f = JSON.parse(readFileSync(fixture, "utf8"));
const tree = path.join(realpathSync(scratch), "tree");
for (const e of f.tree) {
  if (e.dir) mkdirSync(path.join(tree, e.dir), { recursive: true });
  else if (e.file) { mkdirSync(path.dirname(path.join(tree, e.file)), { recursive: true }); writeFileSync(path.join(tree, e.file), ""); }
  else if (e.link) { mkdirSync(path.dirname(path.join(tree, e.link)), { recursive: true }); symlinkSync(e.to, path.join(tree, e.link)); }
}
let differ = 0;
for (const c of f.cases) {
  const want = "root" in c ? c.root : c.crate;
  const home = c.home === null ? path.join(tree, "no-such-home") : path.join(tree, c.home);
  const p = Bun.spawnSync(["bun", "provider.ts", "root", tree + "/" + c.directory], { env: { ...process.env, HOME: home, SECOND_MUT: mut.join(",") } });
  const got = JSON.parse(p.stdout.toString());
  const rel = got === null ? null : path.relative(tree, got);
  if (rel !== want) { differ++; console.log(`differs: ${c.name}: the fixture says ${JSON.stringify(want)}, the second provider ${JSON.stringify(rel)}`); }
}
console.log(`${f.cases.length} vectors, ${differ} differ [${mut.join(",")}]`);
