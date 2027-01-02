import { beforeEach, mock, spyOn } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as shmNative from "@eidnara/shm-native";
import { addonStandIn } from "../test-addon-stand-in";

if (process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET !== "1") {
    const standIn = addonStandIn(shmNative, import.meta.dir);
    mock.module("@eidnara/shm-native", () => standIn);
}

const isolatedDataHome = mkdtempSync(join(tmpdir(), "eidnara-pi-test-xdg-"));

// `getEidnaraStorageDir` falls back to EIDNARA_TEST_DATA_DIR once a test unsets XDG_DATA_HOME.
process.env.EIDNARA_TEST_DATA_DIR = isolatedDataHome;
process.env.XDG_DATA_HOME = isolatedDataHome;
process.env.HOME = isolatedDataHome;
// No settings file stands there, so no test reads the developer's own.
process.env.XDG_CONFIG_HOME = join(isolatedDataHome, "config");
delete process.env.AWS_PROFILE;
delete process.env.AWS_CONFIG_FILE;
delete process.env.AWS_SHARED_CREDENTIALS_FILE;
// OpenCode's clients call the address in them, and a test would take the developer's gateway for its own.
delete process.env.ANTHROPIC_BASE_URL;
delete process.env.OPENAI_BASE_URL;
// Pi's client for Bedrock goes by these.
delete process.env.AWS_ENDPOINT_URL;
delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
delete process.env.AWS_USE_FIPS_ENDPOINT;

process.on("exit", () => {
    rmSync(isolatedDataHome, { recursive: true, force: true });
});

// A test has no harness that says where it sends its calls. Its routes claim the providers at their own addresses,
// whatever an instance of another test file left registered.
const { _resetAddressesForTesting, watchAddresses } = await import(
    "@eidnara/opencode/shared/provider-address"
);
// A list that cannot be read holds for the life of a process, and each test stands for one of its own.
const { _resetUnreadListForTesting } = await import(
    "@eidnara/opencode/hooks/context/module-transport"
);
// A test writes its user file in the moment in which its messages are said, and what was said ahead of a change of that file is not
// offered. So no file counts as changed but where a test asks for that.
const configPaths = await import("@eidnara/opencode/config/config-paths");
const { configureOwnFileChange } = await import("@eidnara/opencode/shared/memory-capture");
beforeEach(() => {
    spyOn(configPaths, "userFileChangedBy").mockReturnValue(undefined);
    configureOwnFileChange(0);
    _resetUnreadListForTesting();
    _resetAddressesForTesting();
    watchAddresses("a test", { current: () => ({}) });
});
