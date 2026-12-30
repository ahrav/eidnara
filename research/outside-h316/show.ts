// Prints one case's record in short. usage: bun show.ts CASE [key]
import { readFileSync } from "node:fs";
const record = JSON.parse(readFileSync(`/home/tsw/research/outside/cases/${process.argv[2]}.json`, "utf8"));
if (process.argv[3]) console.log(JSON.stringify(record[process.argv[3]], null, 1));
else for (const [key, value] of Object.entries(record)) console.log(`${key}: ${JSON.stringify(value).slice(0, 700)}`);
