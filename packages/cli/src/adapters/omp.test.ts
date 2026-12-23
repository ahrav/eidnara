import { afterEach, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { installedPiPackage } from "../lib/pi-helpers";
import { OmpAdapter, readOmpRuntimeEnabled } from "./omp";

const original = {
    HOME: process.env.HOME,
    PATH: process.env.PATH,
    PI_CODING_AGENT_DIR: process.env.PI_CODING_AGENT_DIR,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const roots: string[] = [];

afterEach(() => {
    for (const [key, value] of Object.entries(original)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

// The fixture is an extensionless `#!/bin/sh` script, which `findOnPath` does not accept on Windows.
describe.if(process.platform !== "win32")("OmpAdapter", () => {
    it("detects an enabled Eidnara plugin from omp plugin list", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-adapter-"));
        roots.push(root);
        const bin = join(root, "bin");
        mkdirSync(bin, { recursive: true });
        const omp = join(bin, "omp");
        writeFileSync(
            omp,
            `#!/bin/sh
if [ "$1 $2 $3" = "plugin list --json" ]; then
  printf '%s' '{"npm":[{"name":"@eidnara/pi","version":"0.33.0","enabled":true}],"marketplace":[]}'
fi
`,
            { mode: 0o755 },
        );
        process.env.PATH = bin;
        process.env.HOME = root;
        delete process.env.XDG_DATA_HOME;

        const adapter = new OmpAdapter();
        expect(adapter.isInstalled()).toBe(true);
        expect(adapter.hasPluginEntry()).toBe(true);
    }, 30_000);

    /**
     * The fake reports the plugin installed but disabled, accepts `plugin enable`,
     * then fails the verification `plugin list` and records every plugin command.
     */
    function makeUncertainEnableFake(options: { failDisable: boolean }): {
        root: string;
        commandLog: string;
    } {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-adapter-"));
        roots.push(root);
        const bin = join(root, "bin");
        mkdirSync(bin, { recursive: true });
        const commandLog = join(root, "commands.log");
        const listCount = join(root, "list-count");
        writeFileSync(
            join(bin, "omp"),
            `#!/bin/sh
if [ "$1 $2 $3" = "plugin list --json" ]; then
  if [ -f "${listCount}" ]; then
    echo "list failed" >&2
    exit 1
  fi
  : > "${listCount}"
  printf '%s' '{"npm":[{"name":"@eidnara/pi","version":"0.33.0","enabled":false}],"marketplace":[]}'
elif [ "$1" = "plugin" ]; then
  echo "$1 $2 $3" >> "${commandLog}"
  if [ "$2" = "disable" ] && ${options.failDisable ? "true" : "false"}; then
    echo "disable refused" >&2
    exit 1
  fi
fi
`,
            { mode: 0o755 },
        );
        process.env.PATH = bin;
        process.env.HOME = root;
        delete process.env.XDG_DATA_HOME;
        return { root, commandLog };
    }

    /** The fake reports no Eidnara plugin until `plugin link` runs, then reports it enabled. */
    function makeLinkFake(options: { linkFails: boolean; listFailsAfterLink?: boolean }): {
        commandLog: string;
    } {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-adapter-"));
        roots.push(root);
        const bin = join(root, "bin");
        mkdirSync(bin, { recursive: true });
        const commandLog = join(root, "commands.log");
        const linked = join(root, "linked");
        writeFileSync(
            join(bin, "omp"),
            `#!/bin/sh
if [ "$1 $2 $3" = "plugin list --json" ]; then
  if [ -f "${linked}" ]; then
    if ${options.listFailsAfterLink ? "true" : "false"}; then echo "list failed" >&2; exit 1; fi
    printf '%s' '{"npm":[{"name":"@eidnara/pi","version":"0.33.0","enabled":true}],"marketplace":[]}'
  else
    printf '%s' '{"npm":[],"marketplace":[]}'
  fi
elif [ "$1" = "plugin" ]; then
  echo "$1 $2 $3" >> "${commandLog}"
  if [ "$2" = "link" ]; then
    if ${options.linkFails ? "true" : "false"}; then echo "link refused" >&2; exit 1; fi
    : > "${linked}"
  fi
fi
`,
            { mode: 0o755 },
        );
        process.env.PATH = bin;
        process.env.HOME = root;
        delete process.env.XDG_DATA_HOME;
        return { commandLog };
    }

    it("links the installed package when OMP does not hold the plugin and reports it as added", async () => {
        const { commandLog } = makeLinkFake({ linkFails: false });

        const result = await new OmpAdapter().ensurePluginEntry();

        expect(result.ok).toBe(true);
        expect(result.action).toBe("added");
        expect(readFileSync(commandLog, "utf-8").trim()).toBe(
            `plugin link ${installedPiPackage()}`,
        );
    });

    it("disables the plugin again when the link cannot be verified", async () => {
        const { commandLog } = makeLinkFake({ linkFails: false, listFailsAfterLink: true });

        const result = await new OmpAdapter().ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.message).toContain("could not verify the plugin state");
        expect(result.message).toContain("restored the prior plugin state");
        expect(readFileSync(commandLog, "utf-8").trim().split("\n")).toEqual([
            `plugin link ${installedPiPackage()}`,
            "plugin disable @eidnara/pi",
        ]);
    });

    it("reports a failed link without a second command", async () => {
        const { commandLog } = makeLinkFake({ linkFails: true });

        const result = await new OmpAdapter().ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.message).toContain("link refused");
        expect(readFileSync(commandLog, "utf-8").trim()).toBe(
            `plugin link ${installedPiPackage()}`,
        );
    });

    it("restores the recorded prior state when enablement cannot be verified", async () => {
        const { root, commandLog } = makeUncertainEnableFake({ failDisable: false });
        const lockPath = new OmpAdapter().getConfigPaths().pluginConfigPath;
        mkdirSync(join(lockPath, ".."), { recursive: true });
        writeFileSync(lockPath, JSON.stringify({ plugins: { "@eidnara/pi": { enabled: false } } }));
        expect(lockPath.startsWith(root)).toBe(true);

        const result = await new OmpAdapter().ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.message).toContain("could not verify the plugin state");
        expect(result.message).toContain("restored the prior plugin state");
        expect(readFileSync(commandLog, "utf-8").trim().split("\n")).toEqual([
            "plugin enable @eidnara/pi",
            "plugin disable @eidnara/pi",
        ]);
    }, 30_000);

    it("reports a failed restore with the manual command", async () => {
        const { commandLog } = makeUncertainEnableFake({ failDisable: true });
        const lockPath = new OmpAdapter().getConfigPaths().pluginConfigPath;
        mkdirSync(join(lockPath, ".."), { recursive: true });
        writeFileSync(lockPath, JSON.stringify({ plugins: { "@eidnara/pi": { enabled: false } } }));

        const result = await new OmpAdapter().ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.message).toContain(
            "restoring the prior plugin state failed (disable refused)",
        );
        expect(result.message).toContain("Run `omp plugin disable @eidnara/pi` by hand");
        expect(readFileSync(commandLog, "utf-8")).toContain("plugin disable @eidnara/pi");
    }, 30_000);

    it("names the manual check when the prior state is unknown", async () => {
        const { commandLog } = makeUncertainEnableFake({ failDisable: false });

        const result = await new OmpAdapter().ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.message).toContain("prior enable state could not be read");
        expect(result.message).toContain(
            "run `omp plugin disable @eidnara/pi` if Eidnara must stay off",
        );
        expect(readFileSync(commandLog, "utf-8").trim()).toBe("plugin enable @eidnara/pi");
    }, 30_000);
});

describe.if(process.platform !== "win32")("readOmpRuntimeEnabled", () => {
    it("reads the enable flag from a regular lock file", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-lock-"));
        roots.push(root);
        const lock = join(root, "omp-plugins.lock.json");
        writeFileSync(lock, JSON.stringify({ plugins: { "@eidnara/pi": { enabled: false } } }));
        expect(readOmpRuntimeEnabled(lock)).toBe(false);
    });

    it("returns undefined without blocking when the lock path is a FIFO", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-lock-"));
        roots.push(root);
        const lock = join(root, "omp-plugins.lock.json");
        execFileSync("mkfifo", [lock]);
        const started = performance.now();
        expect(readOmpRuntimeEnabled(lock)).toBeUndefined();
        expect(performance.now() - started).toBeLessThan(5_000);
    });
});
