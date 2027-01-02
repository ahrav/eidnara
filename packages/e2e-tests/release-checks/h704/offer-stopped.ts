// h704: the same offers with the daemon stopped behind Bind: which answers need no daemon.
// Usage: bun offer-stopped.ts <eidnara-host> <home> <data home> <config home> <work directory> <file to wait for>
import { spawn } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";

const [program, home, data, config, workdir, gate] = process.argv.slice(2) as string[];
const env = {
    PATH: process.env.PATH ?? "",
    HOME: home,
    XDG_DATA_HOME: data,
    XDG_CONFIG_HOME: config,
};
const child = spawn(program, ["gateway"], { env, stdio: ["pipe", "pipe", "pipe"] });
const ended = new Promise((resolve) => child.once("exit", resolve));
let out = "";
let err = "";
child.stdout.on("data", (chunk: Buffer) => {
    out += chunk.toString();
});
child.stderr.on("data", (chunk: Buffer) => {
    err += chunk.toString();
});
const ask = async (line: object): Promise<Record<string, unknown>> => {
    const before = out.split("\n").length;
    child.stdin.write(`${JSON.stringify(line)}\n`);
    for (let waited = 0; waited < 300 && out.split("\n").length === before; waited += 1)
        await Bun.sleep(50);
    return JSON.parse(out.trimEnd().split("\n").at(-1) ?? "{}") as Record<string, unknown>;
};
let handle = "";
const show = (what: string, answer: Record<string, unknown>) =>
    console.log(
        `${what}: ${JSON.stringify(answer)
            .replaceAll(handle || "\u0000", "<handle>")
            .slice(0, 300)}`,
    );
const bound = await ask({
    bind: {
        request_id: "b-1",
        versions: [2],
        workspace: "ws-h704",
        principal: "p-h704",
        host_session: "s-h704-offer3",
        sources: ["memory", "host_records"],
        operations: ["find", "read", "capture", "infer", "write"],
        directory: workdir,
        existing_project: true,
    },
});
handle = String(bound.handle ?? "");
show("bind, the daemon running", { outcome: bound.handle ? "bound" : bound });
writeFileSync(`${gate}.bound`, "bound\n");
for (let waited = 0; waited < 1200 && !existsSync(gate); waited += 1) await Bun.sleep(50);
console.log("(the daemon is stopped now)");
show(
    "1 offer: a tool's part of host_records and a user's part",
    await ask({
        capture: {
            request_id: "d-1",
            handle,
            deadline_ms: 5000,
            offer: {
                parts: [
                    {
                        id: "r-1",
                        by: "tool",
                        source: "host_records",
                        text: "The quay book holds h704offerstopped capstan.",
                    },
                    {
                        id: "r-2",
                        by: "user",
                        text: "Please remember h704offerstoppedbeside binnacle.",
                    },
                ],
            },
        },
    }),
);
show(
    "2 write: a put under host_records",
    await ask({
        write: {
            request_id: "d-2",
            handle,
            source: "host_records",
            write_id: "wr-3",
            deadline_ms: 5000,
            put: {
                content: {
                    category: "harbor",
                    summary: "The quay book holds h704offerstoppedput bowsprit.",
                    rationale: "",
                },
            },
        },
    }),
);
show(
    "3 control offer: a user's part alone",
    await ask({
        capture: {
            request_id: "d-3",
            handle,
            deadline_ms: 5000,
            offer: {
                parts: [
                    {
                        id: "r-3",
                        by: "user",
                        text: "Please remember h704offerstoppedcontrol taffrail.",
                    },
                ],
            },
        },
    }),
);
child.stdin.end();
await Promise.race([ended, Bun.sleep(10_000)]);
console.log(`the gateway's standard error:\n${err.replaceAll(handle || "\u0000", "<handle>")}`);
process.exit(0);
