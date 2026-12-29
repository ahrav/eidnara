import { afterEach, describe, expect, it, spyOn } from "bun:test";
import os, { homedir } from "node:os";
import { isAbsolute } from "node:path";
import { envFirstHomeDir, hasHomeDir, hasPiAgentDir } from "./paths";

const ENV_KEYS = ["HOME", "PI_CODING_AGENT_DIR"] as const;

const saved = new Map<string, string | undefined>();

function setEnv(key: (typeof ENV_KEYS)[number], value: string | undefined): void {
    if (!saved.has(key)) saved.set(key, process.env[key]);
    if (value === undefined) delete process.env[key];
    else process.env[key] = value;
}

afterEach(() => {
    for (const [key, value] of saved) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    saved.clear();
});

describe("envFirstHomeDir", () => {
    it.if(process.platform !== "win32")("prefers HOME over the passwd entry on POSIX", () => {
        setEnv("HOME", "/virt/other-home");
        expect(envFirstHomeDir()).toBe("/virt/other-home");
    });

    it.if(process.platform === "win32")("ignores HOME and follows os.homedir() on Windows", () => {
        setEnv("HOME", "C:\\msys64\\home\\fox");
        expect(envFirstHomeDir()).toBe(homedir());
    });

    it.if(process.platform !== "win32")(
        "rejects a relative HOME instead of resolving under the working directory",
        () => {
            // A relative HOME is ignored in favor of the passwd entry; a relative passwd entry
            // (Bun echoes HOME) is refused outright, and the doctors' predicates report no home.
            setEnv("HOME", "rel/home");
            setEnv("PI_CODING_AGENT_DIR", undefined);
            const resolved = envFirstHomeDir();
            expect(isAbsolute(resolved)).toBe(true);
            expect(resolved).not.toBe("rel/home");
            const userInfoSpy = spyOn(os, "userInfo").mockImplementation(() => {
                throw new Error("no passwd entry");
            });
            const homedirSpy = spyOn(os, "homedir").mockImplementation(() => "rel/home");
            try {
                expect(() => envFirstHomeDir()).toThrow("Relative home directory");
                expect(hasHomeDir()).toBe(false);
                expect(hasPiAgentDir()).toBe(false);
            } finally {
                homedirSpy.mockRestore();
                userInfoSpy.mockRestore();
            }
        },
    );

    it.if(process.platform !== "win32")(
        "throws instead of yielding cwd-relative paths without a home",
        () => {
            setEnv("HOME", undefined);
            const userInfoSpy = spyOn(os, "userInfo").mockImplementation(() => {
                throw new Error("no passwd entry");
            });
            const homedirSpy = spyOn(os, "homedir").mockImplementation(() => {
                throw Object.assign(new Error("uv_os_homedir returned ENOENT"), { code: "ENOENT" });
            });
            try {
                expect(() => envFirstHomeDir()).toThrow("No home directory");
            } finally {
                homedirSpy.mockRestore();
                userInfoSpy.mockRestore();
            }
        },
    );
});
