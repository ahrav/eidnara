// A plain probe of seat h374 over the contract's lines, no harness: bun plain.ts <host session> <op> [args]
//   offer <id> <by> <text>     work     result <work_id> <output file>     find <query>     read <key> <revision>
//   all <query>                (a Find, then a Read of every result, each answer printed whole)
// The binding maps the rig's project and lists find, read, capture and infer under versions 1 and 2.
// PRINCIPAL, WORKSPACE, PROJ and OPS (comma separated) change the Bind.
import { readFileSync } from "node:fs";
import { Gateway } from "./gw.ts";

const S = "/data/tsw/tmp/h374.zWOxLu";
const [session, op, ...args] = process.argv.slice(2);
const hostBin = process.env.HOSTBIN ?? `${S}/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const gw = new Gateway(hostBin, process.env);
const bound = await gw.bind({
    workspace: process.env.WORKSPACE ?? "ws-h374",
    principal: process.env.PRINCIPAL ?? "me",
    hostSession: session as string,
    directory: process.env.PROJ === "none" ? undefined : (process.env.PROJ ?? `${S}/proj`),
    operations: (process.env.OPS ?? "find,read,capture,infer").split(","),
    versions: process.env.VERSIONS ? (JSON.parse(process.env.VERSIONS) as number[]) : [1, 2],
});
const short = { ...bound, handle: typeof bound.handle === "string" ? `${bound.handle.slice(0, 8)}…` : bound.handle };
console.log(`BIND ${JSON.stringify(short)}`);
const show = (label: string, answer: Record<string, unknown>): void => console.log(`${label} ${JSON.stringify(answer)}`);
if (op === "offer") show("OFFER", await gw.offer([{ id: args[0] as string, by: args[1] as string, text: args[2] as string }]));
else if (op === "work") show("WORK", await gw.work());
else if (op === "result") show("RESULT", await gw.result(args[0] as string, readFileSync(args[1] as string, "utf8")));
else if (op === "find") show("FIND", await gw.find(args[0] as string));
else if (op === "read") show("READ", await gw.read(args[0] as string, Number(args[1])));
else if (op === "all") {
    const found = await gw.find(args[0] as string, 32);
    show("FIND", found);
    for (const r of (found.results as Array<{ key: string; revision: number }> | undefined) ?? []) show("READ", await gw.read(r.key, r.revision));
}
const status = await gw.close();
console.log(`GATEWAY exit ${status}`);
