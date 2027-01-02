import { afterAll } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import type * as Native from "./shm-native/index";
import { deterministicTestTokenCount } from "./test-token-counter";

/**
 * `@eidnara/shm-native` for the tests of the package at `root` without the built addon. CI runs the files of
 * `native-tests.txt` again with it. A file that makes one of the four calls below and is missing there fails the run at
 * its end, since a caller may catch what a call throws. A child process of a test and another export go unseen.
 */
export function addonStandIn(native: typeof Native, root: string): typeof Native {
    const listed = readFileSync(join(root, "native-tests.txt"), "utf8").trim().split("\n");
    const wrong = new Set(listed.filter((file) => !existsSync(join(root, file))));
    const noted = <Call extends (...args: never[]) => unknown>(call: Call) =>
        ((...args) => {
            // `Bun.main` is the test file that runs. Other packages share a preload and have no list.
            const file = `./${relative(root, Bun.main)}`;
            if (!file.startsWith("./..") && !listed.includes(file)) wrong.add(file);
            return call(...args);
        }) as Call;
    afterAll(() => {
        if (wrong.size > 0) throw new Error(`correct native-tests.txt for ${[...wrong].join(", ")}`);
    });
    const { NativeChannel, probeCapabilities } = native;
    NativeChannel.connectSetup = noted(NativeChannel.connectSetup.bind(NativeChannel));
    const estimateTokens = noted(deterministicTestTokenCount);
    // No other process holds a file, so a test of two runs with the addon alone.
    const tryLockFile = noted(() => true);
    return { ...native, estimateTokens, tryLockFile, probeCapabilities: noted(probeCapabilities) };
}
