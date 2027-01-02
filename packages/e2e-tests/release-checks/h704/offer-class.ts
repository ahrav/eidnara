// h704: requests that state a class or write under a transient source, and what stands of each afterwards.
// Usage: bun offer-class.ts <eidnara-host> <home> <data home> <config home> <work directory>
import { spawn } from "node:child_process";

const [program, home, data, config, workdir] = process.argv.slice(2) as string[];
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
    for (let waited = 0; waited < 200 && out.split("\n").length === before; waited += 1)
        await Bun.sleep(50);
    return JSON.parse(out.trimEnd().split("\n").at(-1) ?? "{}") as Record<string, unknown>;
};
let handle = "";
const show = (what: string, answer: Record<string, unknown>) =>
    console.log(
        `${what}: ${JSON.stringify(answer)
            .replaceAll(handle || "\u0000", "<handle>")
            .slice(0, 500)}`,
    );
const bind = {
    versions: [2],
    workspace: "ws-h704",
    principal: "p-h704",
    host_session: "s-h704-offer2",
    sources: ["memory", "host_records"],
    operations: ["find", "read", "capture", "infer", "write"],
    directory: workdir,
    existing_project: true,
};
show(
    "1 bind with a member that states a class",
    await ask({ bind: { request_id: "b-0", ...bind, retention: { host_records: "durable" } } }),
);
const bound = await ask({ bind: { request_id: "b-1", ...bind } });
handle = String(bound.handle ?? "");
show("2 bind", bound);
show(
    "3 offer: a part of host_records with a member that states a class",
    await ask({
        capture: {
            request_id: "c-1",
            handle,
            deadline_ms: 5000,
            offer: {
                parts: [
                    {
                        id: "q-1",
                        by: "tool",
                        source: "host_records",
                        retention: "durable",
                        text: "The quay book holds h704offerclass gunwale.",
                    },
                ],
            },
        },
    }),
);
show(
    "4 write: a put under host_records",
    await ask({
        write: {
            request_id: "w-1",
            handle,
            source: "host_records",
            write_id: "wr-1",
            deadline_ms: 5000,
            put: {
                content: {
                    category: "harbor",
                    summary: "The quay book holds h704offerput bowsprit.",
                    rationale: "",
                },
            },
        },
    }),
);
show(
    "5 control write: a put under memory",
    await ask({
        write: {
            request_id: "w-2",
            handle,
            source: "memory",
            write_id: "wr-2",
            deadline_ms: 5000,
            put: {
                content: {
                    category: "harbor",
                    summary: "The lock keeper is h704offermemory halyard.",
                    rationale: "",
                },
            },
        },
    }),
);
child.stdin.end();
await Promise.race([ended, Bun.sleep(10_000)]);
console.log(`the gateway's standard error:\n${err.replaceAll(handle || "\u0000", "<handle>")}`);
process.exit(0);
