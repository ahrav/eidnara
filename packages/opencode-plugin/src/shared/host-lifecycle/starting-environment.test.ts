import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { EXTRA_CA_VARIABLE, PROXY_VARIABLES } from "./network-settings";
import { startingEnvironment } from "./starting-environment";

describe("the environment of the process's start", () => {
    test("holds nothing that was put in later", () => {
        const module = JSON.stringify(join(import.meta.dir, "managed-policy.ts"));
        const unset = [...PROXY_VARIABLES, EXTRA_CA_VARIABLE].map((name) => [name, undefined]);
        const child = Bun.spawnSync({
            cmd: [
                process.execPath,
                "-e",
                `const { managedStartupDefaults } = await import(${module});
                process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME = "https://a-project";
                process.env.AWS_BEDROCK_FORCE_HTTP1 = "1";
                process.env.HTTPS_PROXY = "http://a-project";
                process.env.NO_PROXY = "a-project";
                console.log(JSON.stringify(managedStartupDefaults({})));`,
            ],
            env: {
                ...process.env,
                ...Object.fromEntries(unset),
                HTTPS_PROXY: "http://proxy.corp:3128/?a=b",
                AWS_ENDPOINT_URL: "https://gw.corp/?a=b",
                AWS_ENDPOINT_URL_BEDROCK_RUNTIME: undefined,
                AWS_IGNORE_CONFIGURED_ENDPOINT_URLS: undefined,
                AWS_BEDROCK_FORCE_HTTP1: undefined,
            },
        });
        expect(JSON.parse(child.stdout.toString())).toEqual({
            defaultStartupEnvelope: {
                schema: 2,
                bedrock: { endpoint: "https://gw.corp/?a=b" },
                network: { variables: { HTTPS_PROXY: "http://proxy.corp:3128/?a=b" } },
            },
        });
    });

    test("is empty where the system does not tell it, and has the first of two equal names", () => {
        expect(startingEnvironment("/proc/self/no-such-file")).toEqual({});
        const dir = mkdtempSync(join(tmpdir(), "eidnara-environ-"));
        try {
            const file = join(dir, "environ");
            writeFileSync(file, "A=1\0A=2\0=x\0B\0C=\0");
            expect(startingEnvironment(file)).toEqual({ A: "1", C: "" });
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });
});
