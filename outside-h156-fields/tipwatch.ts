// Twelve passes of one session: the time of each and the tip its memory read answered at.
import { firstPass, now, open } from "./lib";
const s = await open(process.argv[2] ?? "pi", `h156-tipwatch-${Date.now()}`);
for (let i = 0; i < 12; i++) {
    const t0 = now();
    const r = await s.call(firstPass(s, "Please list the open tasks of this week.", `t${i}`));
    console.log(i, r.action, (now() - t0).toFixed(1), "known_as_of", r.project_memory?.known_as_of, "revision", r.project_memory?.revision);
}
await s.close();
process.exit(0);
