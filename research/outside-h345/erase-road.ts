// Seat h345: the README's road to the memory of a project whose folder is gone ("named by its old path once a
// directory stands there again; an empty one is enough"), on the tip and with the pin. Research file.
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync } from "node:fs";
import { Gateway, gatewayEnv, HOST_BIN, seedRule, sh, startHost } from "/data/tsw/tmp/h345.euOxyj/lib.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const DATA = `${S}/de-${NAME}`;
const base = `${S}/we-${NAME}`;

const workspace = (...args: string[]): string => {
    const run = spawnSync(HOST_BIN, ["workspace", ...args], { encoding: "utf8", env: gatewayEnv(DATA) });
    return `exit ${run.status}: ${`${run.stdout} ${run.stderr}`.trim().replaceAll(S, "$S")}`;
};
const given = async (directory: string, word: string): Promise<number> => {
    const g = new Gateway(DATA);
    try {
        const answer = await g.bindMapped(directory);
        if (typeof answer.handle !== "string") throw new Error(`bind refused: ${JSON.stringify(answer)}`);
        for (let asked = 0; asked < 100; asked++) {
            const found = await g.find(word);
            if (String(((found.sources as { outcome?: string }[] | undefined)?.[0] ?? {}).outcome) !== "unavailable") break;
            await Bun.sleep(100);
        }
        return (await g.texts(word)).length;
    } finally {
        await g.close();
    }
};

const host = await startHost(DATA);
try {
    rmSync(base, { recursive: true, force: true });
    const P = `${base}/proj`;
    mkdirSync(P, { recursive: true });
    console.log(`${NAME}: seeded: ${seedRule(DATA, P, "r1", "Rule ONEX: deploy on Tuesdays only.").ok}`);
    console.log(`${NAME}: show, the folder as it was: ${workspace("show", "--workspace", "any", "--directory", P)}`);
    rmSync(P, { recursive: true });
    mkdirSync(P);
    console.log(`${NAME}: the folder deleted and an empty one made at its path, as the README says for a project that was deleted`);
    console.log(`${NAME}: show: ${workspace("show", "--workspace", "any", "--directory", P)}`);
    console.log(`${NAME}: delete-memory: ${workspace("delete-memory", "--workspace", "any", "--directory", P, "--operator", "op-1")}`);
    console.log(`${NAME}: show behind the delete: ${workspace("show", "--workspace", "any", "--directory", P)}`);
    const pins = sh(`find '${DATA}' -path '*place-pins*' -type f | head -5`);
    if (pins !== "") {
        // What the first folder's project still holds, read by taking the pin away by hand.
        for (const pin of pins.split("\n")) rmSync(pin);
        console.log(`${NAME}: with the pin removed by hand, a Bind at the path finds of the first folder's rule: ${await given(P, "ONEX")}`);
        console.log(`${NAME}: show then: ${workspace("show", "--workspace", "any", "--directory", P)}`);
    } else {
        console.log(`${NAME}: a Bind at the path finds of the first folder's rule: ${await given(P, "ONEX")}`);
    }
} finally {
    await host.stop().catch(() => undefined);
}
