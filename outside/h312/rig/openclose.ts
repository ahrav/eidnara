// Seat h312: a Pi session of the project opened and closed with nothing typed. bun openclose.ts <person> <label> <seconds>
import { homeOf, personEnv, PiSession, S, setCell, sleep } from "./lib";
const [person, label, seconds] = process.argv.slice(2) as [string, string, string];
setCell(person, label);
const s = await PiSession.open(`${homeOf(person)}/work/shop`, personEnv(person), `${S}/out/rec/${person}/${label}-openclose.jsonl`, "--no-session");
await sleep(Number(seconds) * 1000);
console.log(JSON.stringify(s.told.filter((t) => !/^\[setStatus\]/.test(t))).slice(0, 600));
await s.quit();
process.exit(0);
