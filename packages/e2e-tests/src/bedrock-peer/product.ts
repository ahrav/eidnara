import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { noteFixtureRoot, removeFixtureRoot } from "../rust-runner/fixture-root";
import { type HermeticHostOptions, HermeticHostStack } from "../rust-runner/hermetic-host";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "./harness-runtime";
import {
    AWS_ENV,
    CREDENTIALS,
    isolateProviderEnv,
    MODEL_REF,
    type Peers,
    startPeers,
    stopPeers,
} from "./scenario";

/** The peers of a run whose only model credential is Bedrock's, and what a daemon of such a run is started with. */
export interface BedrockProduct {
    readonly peers: Peers;
    /**
     * Starts a daemon on `dataDir`, whose model calls go through the real harnesses to the peer. A key of `daemonConfig`
     * takes the place of this start's own key of that name.
     */
    startHost(
        dataDir: string,
        fixtureBin: string,
        options?: Pick<
            HermeticHostOptions,
            "daemonConfig" | "daemonEnv" | "productionSearchManifest"
        >,
    ): Promise<HermeticHostStack>;
    stop(): Promise<void>;
}

/** Writes the file that names the pinned harnesses into `dir` and returns its path. */
function prepareRuntime(dir: string, peers: Peers): string {
    const detected = detectHarnessRuntimeSources();
    if (!detected.ok) throw new Error(detected.reason);
    return writeHarnessRuntime({
        dir,
        sources: detected.sources,
        piInstall: ensurePiInstall(),
        opencodeBaseUrl: peers.closure.http1Url,
        piBaseUrl: peers.closure.h2Url,
        anthropicSentinelUrl: peers.sentinel.http1Url,
        credentials: CREDENTIALS,
    });
}

/**
 * It takes the provider variables out of this process's environment until `stop`. Where the start fails half-way it
 * puts them back and closes the peers, so that the files behind it run as if it had never begun.
 */
export async function startBedrockProduct(
    prepare = prepareRuntime,
    start = (options: HermeticHostOptions) => HermeticHostStack.start(options),
): Promise<BedrockProduct> {
    const restoreEnv = isolateProviderEnv();
    let peers: Peers | undefined;
    let dir: string | undefined;
    const stop = async (): Promise<void> => {
        try {
            await stopPeers(peers);
            if (dir) removeFixtureRoot(dir);
        } finally {
            restoreEnv();
        }
    };
    try {
        peers = await startPeers();
        dir = noteFixtureRoot(mkdtempSync(join(tmpdir(), "eidnara-bedrock-product-")));
        const harnessRuntime = prepare(dir, peers);
        return {
            peers,
            stop,
            startHost: (dataDir, fixtureBin, options = {}) =>
                start({
                    dataDir,
                    fixtureBin,
                    startTimeoutMs: 180_000,
                    harnessRuntime,
                    credentialSource: AWS_ENV,
                    daemonConfig: {
                        history_summarizer: { module_model: MODEL_REF },
                        ...options.daemonConfig,
                    },
                    daemonEnv: options.daemonEnv,
                    productionSearchManifest: options.productionSearchManifest,
                }),
        };
    } catch (error) {
        await stop();
        throw error;
    }
}
