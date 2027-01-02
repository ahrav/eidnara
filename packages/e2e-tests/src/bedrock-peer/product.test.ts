import { afterEach, describe, expect, it } from "bun:test";
import { existsSync } from "node:fs";
import type { HermeticHostOptions, HermeticHostStack } from "../rust-runner/hermetic-host";
import { startBedrockProduct } from "./product";
import { CREDENTIALS, chosen, MODEL_REF, type Peers, startPeers } from "./scenario";
import { BedrockPeer } from "./server";

const NAME = "AWS_REGION";
const before = process.env[NAME];

afterEach(() => {
    if (before === undefined) delete process.env[NAME];
    else process.env[NAME] = before;
});

const answers = (url: string): Promise<boolean> =>
    fetch(url).then(
        () => true,
        () => false,
    );

describe("the start of a Bedrock product", () => {
    it("leaves the environment and no peer behind where it fails half-way", async () => {
        process.env[NAME] = "of-the-machine";
        let seen:
            | { dir: string; url: string; peers: Peers; region: string | undefined }
            | undefined;
        const start = startBedrockProduct((dir, peers) => {
            seen = { dir, peers, url: peers.live.http1Url, region: process.env[NAME] };
            throw new Error("no pinned harness");
        });
        await expect(start).rejects.toThrow("no pinned harness");
        expect(seen?.region).toBeUndefined();
        expect(process.env[NAME]).toBe("of-the-machine");
        expect(existsSync(seen?.dir ?? "/")).toBe(false);
        expect(await answers(seen?.url ?? "")).toBe(false);
    });

    it("leaves no peer behind where one of the three does not start", async () => {
        const urls: string[] = [];
        let made = 0;
        const start = startPeers(() => {
            const peer = new BedrockPeer(CREDENTIALS);
            const begin = peer.start.bind(peer);
            const isSecond = ++made === 2;
            peer.start = async () => {
                if (isSecond) throw new Error("no port");
                await begin();
                urls.push(peer.http1Url);
            };
            return peer;
        });
        await expect(start).rejects.toThrow("no port");
        expect(urls).toHaveLength(2);
        for (const url of urls) expect(await answers(url)).toBe(false);
    });

    it("keeps the provider variables away until it is stopped", async () => {
        process.env[NAME] = "of-the-machine";
        const product = await startBedrockProduct((dir) => dir);
        expect(process.env[NAME]).toBeUndefined();
        const url = product.peers.live.http1Url;
        expect(await answers(url)).toBe(true);
        await product.stop();
        expect(process.env[NAME]).toBe("of-the-machine");
        expect(await answers(url)).toBe(false);
    });

    it("takes the three settings of a host that a caller names, and no other key of what it is given", async () => {
        const started: HermeticHostOptions[] = [];
        const product = await startBedrockProduct(
            (dir) => dir,
            async (options) => {
                started.push(options);
                return {} as HermeticHostStack;
            },
        );
        const given = {
            daemonConfig: { source_capture: {} },
            daemonEnv: { HOME: "/a/home" },
            productionSearchManifest: "/a/payload-manifest.json",
            dataDir: "/elsewhere",
        };
        try {
            await product.startHost("/data", "/fixture");
            await product.startHost("/data", "/fixture", { daemonConfig: undefined });
            await product.startHost("/data", "/fixture", given);
        } finally {
            await product.stop();
        }
        const model = { history_summarizer: { module_model: MODEL_REF } };
        const taken = started.map((options) => [
            options.dataDir,
            options.daemonConfig,
            options.daemonEnv,
            options.productionSearchManifest,
        ]);
        expect(taken).toEqual([
            ["/data", model, undefined, undefined],
            ["/data", model, undefined, undefined],
            [
                "/data",
                { ...model, ...given.daemonConfig },
                given.daemonEnv,
                given.productionSearchManifest,
            ],
        ]);
    });

    it("gives a talk's user file the settings of a session alone", () => {
        const settings = { retention: { transient_tools: ["a_tool"] } };
        const given = {
            ...settings,
            principal: "another",
            host: { connection_file: "/elsewhere" },
        };
        expect(JSON.parse(JSON.stringify(chosen(given)))).toEqual(settings);
        expect(JSON.stringify(chosen())).toBe("{}");
    });
});
