import { afterAll, beforeEach, mock, spyOn } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import * as shmNative from "@eidnara/shm-native";
import { addonStandIn } from "../test-addon-stand-in";

if (process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET !== "1") {
    const standIn = addonStandIn(shmNative, import.meta.dir);
    mock.module("@eidnara/shm-native", () => standIn);
}

const isolatedRoot = mkdtempSync(join(tmpdir(), "eidnara-plugin-test-xdg-"));
const isolatedDataHome = join(isolatedRoot, "data");
const isolatedConfigHome = join(isolatedRoot, "config");
mkdirSync(isolatedDataHome);
mkdirSync(isolatedConfigHome);

// EIDNARA_TEST_DATA_DIR remains set when tests delete XDG_DATA_HOME.
process.env.EIDNARA_TEST_DATA_DIR = isolatedDataHome;
process.env.XDG_DATA_HOME = isolatedDataHome;
// OpenCode's database is looked for below XDG_DATA_HOME, unless this variable names another file.
delete process.env.OPENCODE_DB;

// getOpenCodeConfigDir prefers OPENCODE_CONFIG_DIR over XDG_CONFIG_HOME. Setting both keeps config
// writes out of the developer's real ~/.config/opencode, including from a test that clears
// OPENCODE_CONFIG_DIR to exercise the XDG fallback.
process.env.XDG_CONFIG_HOME = isolatedConfigHome;
// The loaders look below HOME as well. The end-to-end tests share this file and need the real toolchain and npm's cache. Cargo's
// home keeps one path in every process, since cargo builds the dependencies anew for another.
process.env.CARGO_HOME ||= resolve(homedir(), ".cargo");
process.env.RUSTUP_HOME ||= resolve(homedir(), ".rustup");
const npmCache = resolve(homedir(), ".npm");
if (existsSync(npmCache)) symlinkSync(npmCache, join(isolatedRoot, ".npm"));
process.env.HOME = isolatedRoot;
process.env.OPENCODE_CONFIG_DIR = join(isolatedConfigHome, "opencode");
// The conflict check reads what these name as further layers of OpenCode's configuration.
delete process.env.OPENCODE_CONFIG;
delete process.env.OPENCODE_CONFIG_CONTENT;
// Capture is off under it, whatever Eidnara's own files say.
delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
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

// Bun does not run process `exit` listeners when it tears down test workers, so cleanup uses a
// run-wide `afterAll` hook; hooks registered in a preload file run once for the whole invocation.
afterAll(() => {
    rmSync(isolatedRoot, { recursive: true, force: true });
});

// A test has no harness that says where it sends its calls. Its routes claim the providers at their own addresses,
// whatever an instance of another test file left registered. Nor does a file with a list that cannot be read, which an
// instance holds to for the life of its process, count for the next test.
const { _resetAddressesForTesting, watchAddresses } = await import("./src/shared/provider-address");
const { _resetUnreadListForTesting } = await import("./src/hooks/context/module-transport");
// A test writes its user file in the moment in which its messages are said, and what was said ahead of a change of that file is not
// offered. So no file counts as changed but where a test asks for that.
const configPaths = await import("./src/config/config-paths");
const { configureOwnFileChange } = await import("./src/shared/memory-capture");
beforeEach(() => {
    spyOn(configPaths, "userFileChangedBy").mockReturnValue(undefined);
    configureOwnFileChange(0);
    _resetUnreadListForTesting();
    _resetAddressesForTesting();
    watchAddresses("a test", { current: () => ({}) });
});
