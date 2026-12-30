// Seat h303: the agent's search tool asked by object ids alone. bun idsearch.ts <person> <label> <id>...
import { peerRecords, sleep } from "./lib";
import { open } from "./sess";
const [person, label, ...ids] = process.argv.slice(2) as string[];
const cell = `idsearch-${label}`;
const s = await open(person as string, cell);
for (const id of ids) {
    const from = peerRecords(person as string, cell).length;
    await s.prompt(`CALL eidnara_search {"query":"${id}"}`).catch(() => "");
    await sleep(400);
    const last = peerRecords(person as string, cell).slice(from).filter((r) => r.caller === "conversation").at(-1);
    const result = JSON.stringify(last?.body?.messages?.at(-1) ?? last?.cut ?? {});
    console.log(`${id}: ${(result.match(/qvx\d\dzed/g) ?? []).join(",") || "no made-up word"} | ${result.replace(/\\n/g, " ").slice(result.indexOf("toolResult"), result.indexOf("toolResult") + 420)}`);
}
await s.quit();
process.exit(0);
