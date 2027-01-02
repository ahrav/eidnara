import { afterAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type InstalledHarness, runStartFile } from "./start-file";

const home = mkdtempSync(join(tmpdir(), "eidnara-start-file-"));
afterAll(() => rmSync(home, { recursive: true, force: true }));
const opencode = join(home, "opencode");
writeFileSync(opencode, "");

function run(
    env: Record<string, string | undefined>,
    found: { opencode?: InstalledHarness; pi?: InstalledHarness } = {},
    isTerminal = false,
) {
    const out: string[] = [];
    const said: string[] = [];
    const status = runStartFile({
        env: { HOME: home, ...env },
        installed: (harness) => found[harness],
        isTerminal,
        stdout: (line) => out.push(line),
        stderr: (line) => said.push(line),
    });
    return { status, out, said: said.join("\n") };
}

describe("eidnara daemon start-file", () => {
    it("writes the keys, the proxy, the Bedrock address and the harness, and says no key's value", () => {
        const env = {
            OPENAI_API_KEY: "made-up-value",
            HTTPS_PROXY: "http://proxy.example:3128",
            AWS_ENDPOINT_URL_BEDROCK_RUNTIME: "https://bedrock.example",
            PATH: "/usr/bin",
            SOMETHING_ELSE: "stays-here",
        };
        const { status, out, said } = run(env, {
            opencode: { executable: opencode, interpreterVersion: "24.24.0" },
        });
        expect(status).toBe(0);
        expect(out).toHaveLength(1);
        const file = JSON.parse(out[0] as string);
        expect(file).toMatchObject({
            schema: 2,
            credentials: { OPENAI_API_KEY: "made-up-value" },
            network: { variables: { HTTPS_PROXY: "http://proxy.example:3128" } },
            bedrock: { endpoint: "https://bedrock.example" },
            opencode: { source_roots: { runtime: opencode } },
        });
        expect(Object.keys(file).sort()).toEqual([
            "bedrock",
            "credentials",
            "network",
            "opencode",
            "schema",
        ]);
        expect(out[0]).not.toContain("stays-here");
        expect(said).toContain("Keys: OPENAI_API_KEY");
        expect(said).toContain("Pi: not found here");
        expect(said).not.toContain("made-up-value");
    });

    it("takes the proxy that Pi's own settings name where Pi is there", () => {
        mkdirSync(join(home, "agent"), { recursive: true });
        writeFileSync(join(home, "agent", "settings.json"), '{"httpProxy":"http://pi.example:1"}');
        const env = { PI_CODING_AGENT_DIR: join(home, "agent") };
        const pi = { executable: opencode, entrypoint: opencode, interpreterVersion: "1.0.0" };
        const withPi = JSON.parse(run(env, { pi }).out[0] as string);
        expect(withPi.network.variables.HTTPS_PROXY).toBe("http://pi.example:1");
        // A harness of another release is named by the digest alone, for a copy that the daemon can have.
        expect(withPi.pi.source_roots).toEqual({});
        expect(JSON.parse(run(env).out[0] as string).network?.variables).toBeUndefined();
    });

    it("writes nothing to a terminal, and nothing for an AWS profile that no start takes", () => {
        const shown = run({ OPENAI_API_KEY: "made-up-value" }, {}, true);
        expect([shown.status, shown.out]).toEqual([2, []]);
        expect(shown.said).not.toContain("made-up-value");
        const refused = run({ AWS_PROFILE: "work" });
        expect([refused.status, refused.out]).toEqual([1, []]);
        expect(refused.said).toContain("AWS_REGION");
    });
});
