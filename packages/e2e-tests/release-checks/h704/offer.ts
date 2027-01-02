// h704: capture offers through the installed gateway: a part of a transient source beside a user's part,
// and what stands of each offer afterwards. Usage: bun offer.ts <eidnara-host> <home> <data home> <config home> <work directory>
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
            .slice(0, 900)}`,
    );
const bound = await ask({
    bind: {
        request_id: "b-1",
        versions: [2],
        workspace: "ws-h704",
        principal: "p-h704",
        host_session: "s-h704-offer",
        sources: ["memory", "host_records"],
        operations: ["find", "read", "capture", "infer"],
        directory: workdir,
        existing_project: true,
    },
});
handle = String(bound.handle ?? "");
show("bind", bound);
const transient = {
    id: "p-1",
    by: "tool",
    source: "host_records",
    text: "The quay book holds h704offertransient capstan for the harbor office.",
};
const beside = {
    id: "p-2",
    by: "user",
    text: "Please remember that the pilot boat leaves at h704offerbeside binnacle.",
};
const capture = (request_id: string, form: object) =>
    ask({ capture: { request_id, handle, deadline_ms: 5000, ...form } });
show(
    "1 offer: a tool's part of host_records and a user's part",
    await capture("c-1", { offer: { parts: [transient, beside] } }),
);
show("2 the same offer again", await capture("c-2", { offer: { parts: [transient, beside] } }));
show(
    "3 offer: the tool's part of host_records alone",
    await capture("c-3", { offer: { parts: [transient] } }),
);
show(
    "4 offer: an assistant's part of host_records",
    await capture("c-4", {
        offer: {
            parts: [
                {
                    id: "p-5",
                    by: "assistant",
                    source: "host_records",
                    text: "The quay book says h704offerrestated fiddle.",
                },
            ],
        },
    }),
);
show("5 work, ahead of any accepted offer", await capture("c-5", { work: {} }));
show(
    "6 control offer: a user's part alone",
    await capture("c-6", {
        offer: {
            parts: [
                {
                    id: "p-3",
                    by: "user",
                    text: "Please remember that the ferry berth is h704offercontrol taffrail.",
                },
            ],
        },
    }),
);
show(
    "7 control offer: a tool's part of memory",
    await capture("c-7", {
        offer: {
            parts: [
                {
                    id: "p-4",
                    by: "tool",
                    source: "memory",
                    text: "The tide table reads h704offerdurable scupper.",
                },
            ],
        },
    }),
);
await Bun.sleep(1500);
show("8 work", await capture("c-8", { work: {} }));
child.stdin.end();
await Promise.race([ended, Bun.sleep(10_000)]);
console.log(`the gateway's standard error:\n${err.replaceAll(handle || "\u0000", "<handle>")}`);
process.exit(0);
