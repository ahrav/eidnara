// Holds <n> bindings of plain gateways open for <seconds> (seat h374): bun hold.ts <n> <seconds>
// Each takes one of the daemon's connections, as each running tool-mode server does. Prints what each Bind answered.
import { Gateway } from "./gw.ts";

const S = "/data/tsw/tmp/h374.zWOxLu";
const n = Number(process.argv[2]);
const seconds = Number(process.argv[3]);
const hostBin = `${S}/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const held: Gateway[] = [];
const words: string[] = [];
for (let i = 0; i < n; i++) {
    const gw = new Gateway(hostBin, process.env);
    const bound = await gw.bind({ workspace: `ws-hold-${i}`, principal: "me", hostSession: `hold-${i}`, operations: ["find", "read"], versions: [1] });
    words.push(typeof bound.handle === "string" ? "bound" : String(bound.refusal ?? "ended"));
    held.push(gw);
}
console.log(`HELD ${words.join(" ")}`);
await new Promise((r) => setTimeout(r, seconds * 1000));
for (const gw of held) await gw.close();
console.log("RELEASED");
