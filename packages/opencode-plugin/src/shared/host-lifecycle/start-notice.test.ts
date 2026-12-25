import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { createLazyManagedDemandStart } from "../../hooks/context/module-transport";
import { _resetProcessAwsSourceForTesting } from "../host-client/aws-source";
import * as hostLifecycle from "./index";
import {
    createStartRefusalAnnouncer,
    credentialProcessProfile,
    isPersistentStartRefusal,
    KERNEL_UNSUPPORTED_NOTICE,
    managedStartNotice,
    STORAGE_UNAVAILABLE_NOTICE,
} from "./start-notice";

const roots: string[] = [];
const root = (): string => {
    const dir = mkdtempSync(join(tmpdir(), "eidnara-start-notice-"));
    roots.push(dir);
    return dir;
};

afterEach(() => {
    for (const dir of roots.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function awsEnv(config: string, profile: string, credentials?: string): Record<string, string> {
    const dir = root();
    const file = join(dir, "config");
    writeFileSync(file, config);
    const env = { HOME: dir, AWS_PROFILE: profile, AWS_REGION: "us-west-2", AWS_CONFIG_FILE: file };
    if (credentials === undefined) return env;
    const shared = join(dir, "credentials");
    writeFileSync(shared, credentials);
    return { ...env, AWS_SHARED_CREDENTIALS_FILE: shared };
}

async function withProcessEnv<T>(
    overrides: Record<string, string | undefined>,
    body: () => Promise<T>,
): Promise<T> {
    const saved = Object.fromEntries(
        Object.keys(overrides).map((name) => [name, process.env[name]]),
    );
    const apply = (values: Record<string, string | undefined>): void => {
        for (const [name, value] of Object.entries(values)) {
            if (value === undefined) delete process.env[name];
            else process.env[name] = value;
        }
    };
    apply(overrides);
    _resetProcessAwsSourceForTesting();
    try {
        return await body();
    } finally {
        apply(saved);
        _resetProcessAwsSourceForTesting();
    }
}

describe("managed start notice", () => {
    it("names a selected profile whose section runs credential_process", () => {
        const config = [
            "[profile midway]",
            "credential_process = ada credentials print --profile=midway",
            "[profile sso]",
            "sso_session = corp",
        ].join("\n");
        expect(credentialProcessProfile(awsEnv(config, "midway"))).toBe("midway");
        expect(credentialProcessProfile(awsEnv(config, "sso"))).toBeUndefined();
        expect(
            credentialProcessProfile(awsEnv("[default]\ncredential_process=x\n", "default")),
        ).toBe("default");
        expect(credentialProcessProfile({ AWS_REGION: "us-west-2" })).toBeUndefined();
    });

    it("reads section headers with trailing comments as the AWS profile parser does", () => {
        const following = [
            "[profile dev]",
            "sso_session = corp",
            "[profile midway] # ada",
            "credential_process = ada credentials print",
        ].join("\n");
        expect(credentialProcessProfile(awsEnv(following, "dev"))).toBeUndefined();
        expect(credentialProcessProfile(awsEnv(following, "midway"))).toBe("midway");
        const selected = "[profile midway] ; corp\ncredential_process = ada\n";
        expect(credentialProcessProfile(awsEnv(selected, "midway"))).toBe("midway");
    });

    it("finds credential_process in the shared credentials file as native admission merges it", () => {
        const config = "[profile midway]\nregion = us-west-2\n";
        const credentials = "[midway]\ncredential_process = ada credentials print\n";
        expect(credentialProcessProfile(awsEnv(config, "midway", credentials))).toBe("midway");
        expect(
            credentialProcessProfile(
                awsEnv(config, "midway", "[default]\naws_access_key_id = k\n"),
            ),
        ).toBeUndefined();
        // A `[profile x]` header is a plain section named "profile x" in the credentials file.
        expect(
            credentialProcessProfile(
                awsEnv(config, "midway", "[profile midway]\ncredential_process = x\n"),
            ),
        ).toBeUndefined();
    });

    it("follows a role chain to the source profile that runs credential_process", () => {
        const role = "role_arn = arn:aws:iam::123456789012:role/dev";
        const chain = [
            "[profile dev]",
            role,
            "source_profile = midway",
            "[profile midway]",
            "credential_process = ada credentials print",
        ].join("\n");
        expect(credentialProcessProfile(awsEnv(chain, "dev"))).toBe("midway");
        const notice = managedStartNotice("harness_unavailable", null, awsEnv(chain, "dev"));
        expect(notice).toContain('AWS profile "midway", the source profile of "dev", supplies');
        const sourceInCredentials = awsEnv(
            `[profile dev]\n${role}\nsource_profile = midway\n`,
            "dev",
            "[midway]\ncredential_process = x\n",
        );
        expect(credentialProcessProfile(sourceInCredentials)).toBe("midway");
        // Traversal requires role_arn and an existing source section.
        const roleless =
            "[profile dev]\nsource_profile = midway\n[profile midway]\ncredential_process = x\n";
        expect(credentialProcessProfile(awsEnv(roleless, "dev"))).toBeUndefined();
        const missing = `[profile dev]\n${role}\nsource_profile = gone\n`;
        expect(credentialProcessProfile(awsEnv(missing, "dev"))).toBeUndefined();
        const cycle = `[profile a]\n${role}\nsource_profile = b\n[profile b]\n${role}\nsource_profile = a\n`;
        expect(credentialProcessProfile(awsEnv(cycle, "a"))).toBeUndefined();
        const self = `[profile a]\n${role}\nsource_profile = a\n`;
        expect(credentialProcessProfile(awsEnv(self, "a"))).toBeUndefined();
    });

    it("ignores a credential_process continuation line nested under another property", () => {
        const nested = "[profile dev]\nsso_session = corp\ns3 =\n  credential_process = x\n";
        expect(credentialProcessProfile(awsEnv(nested, "dev"))).toBeUndefined();
    });

    it("skips a config path that is not a bounded regular file without blocking", () => {
        const dir = root();
        const fifo = join(dir, "config");
        execFileSync("mkfifo", [fifo]);
        const env = {
            HOME: dir,
            AWS_PROFILE: "dev",
            AWS_REGION: "us-west-2",
            AWS_CONFIG_FILE: fifo,
        };
        expect(credentialProcessProfile(env)).toBeUndefined();
        const large = awsEnv(
            `[profile dev]\ncredential_process = x\n#${"x".repeat(256 * 1024)}\n`,
            "dev",
        );
        expect(credentialProcessProfile(large)).toBeUndefined();
    });

    it("explains a credential_process refusal and an install-layout refusal", () => {
        const env = awsEnv("[profile midway]\ncredential_process = ada\n", "midway");
        const harness = managedStartNotice("harness_unavailable", null, env);
        expect(harness).toContain("Eidnara is off");
        expect(harness).toContain(
            'AWS profile "midway" supplies credentials through credential_process',
        );
        expect(harness).not.toContain("static-key profiles");
        expect(harness).toContain(
            "role profiles, including a role whose source profile holds static keys",
        );
        expect(managedStartNotice("unsupported_install_layout", null, {})).toContain(
            "install the tarballs of the release into one directory",
        );
        expect(managedStartNotice("native_payload_missing", "reinstall_eidnara", {})).toContain(
            "Suggested fix: reinstall eidnara.",
        );
    });

    it("names the stop ahead of the advice where a daemon that is not confirmed as ours runs", () => {
        const seen: string[] = [];
        for (const [state, reason, remediation, said] of [
            ["running", "native_payload_invalid", "reinstall_eidnara", true],
            ["running", "incompatible_daemon", "align_versions", true],
            ["running", "authentication_failed", "inspect_daemon_process", false],
            ["stopped", "native_payload_invalid", "reinstall_eidnara", false],
            [undefined, "native_payload_invalid", "reinstall_eidnara", false],
        ] as const) {
            const announcer = createStartRefusalAnnouncer(() => ({}));
            announcer.listen((notice) => seen.push(notice));
            announcer.refused(reason, remediation, undefined, state);
            const notice = seen.pop();
            if (said) {
                expect(notice).toBe(
                    `Eidnara is off in this process (${reason}). The daemon that runs is not confirmed as this install's. ` +
                        "It can be from before an upgrade. Close every harness, run `eidnara daemon stop` " +
                        "with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. If this comes back " +
                        "and you use two harnesses, install the same release for both. " +
                        `Suggested fix: ${remediation.replaceAll("_", " ")}.`,
                );
            } else {
                expect(notice).toContain(`Suggested fix: ${remediation.replaceAll("_", " ")}.`);
                expect(notice).not.toContain("daemon stop");
            }
        }
    });

    it("prefers the native harness remediation over the AWS profile hint", () => {
        const env = awsEnv("[profile midway]\ncredential_process = ada\n", "midway");
        const notice = managedStartNotice(
            "harness_unavailable",
            "restart_with_supported_harness",
            env,
        );
        expect(notice).toContain("Suggested fix: restart with supported harness.");
        expect(notice).not.toContain("credential_process");
        expect(managedStartNotice("harness_unavailable", null, env)).toContain(
            'AWS profile "midway" supplies credentials through credential_process',
        );
    });

    it("explains an inadmissible AWS source selection", () => {
        const notice = managedStartNotice("harness_unavailable", null, {
            HOME: "/home/u",
            AWS_PROFILE: "corp",
        });
        expect(notice).toContain(
            "The AWS source selection is not admissible (AWS_REGION: missing)",
        );
    });

    it("stays silent for a compatibility probe that missed its budget after a start", () => {
        expect(isPersistentStartRefusal("native_probe_unavailable")).toBe(false);
        expect(isPersistentStartRefusal("startup_timeout")).toBe(false);
        expect(isPersistentStartRefusal("lifecycle_busy")).toBe(false);
        expect(isPersistentStartRefusal("unsupported_install_layout")).toBe(true);
        expect(isPersistentStartRefusal("harness_unavailable")).toBe(true);
        const announcer = createStartRefusalAnnouncer(() => ({}));
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.refused("native_probe_unavailable", "run_daemon_restart");
        expect(seen).toEqual([]);
    });

    it("announces a timeout reason once it repeats", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}));
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.refused("native_probe_unavailable", "run_daemon_restart");
        announcer.refused("native_probe_unavailable", "run_daemon_restart");
        expect(seen).toEqual([]);
        announcer.refused("native_probe_unavailable", "run_daemon_restart");
        expect(seen).toHaveLength(1);
        expect(seen[0]).toContain(
            "did not start or gave no answer in 3 attempts (native_probe_unavailable)",
        );
        expect(seen[0]).toContain("Suggested fix: run daemon restart.");
        announcer.refused("native_probe_unavailable", "run_daemon_restart");
        announcer.refused("startup_timeout", "inspect_daemon_process");
        announcer.refused("startup_timeout", "inspect_daemon_process");
        expect(seen).toHaveLength(1);
        announcer.refused("startup_timeout", "inspect_daemon_process");
        expect(seen).toHaveLength(2);
        expect(seen[1]).toContain("startup_timeout");
    });

    it("counts a timeout result shared by coalesced demands as one attempt", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}));
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        const shared = {};
        announcer.refused("startup_timeout", "inspect_daemon_process", shared);
        announcer.refused("startup_timeout", "inspect_daemon_process", shared);
        announcer.refused("startup_timeout", "inspect_daemon_process", shared);
        expect(seen).toEqual([]);
        announcer.refused("startup_timeout", "inspect_daemon_process", {});
        expect(seen).toEqual([]);
        announcer.refused("startup_timeout", "inspect_daemon_process", {});
        expect(seen).toHaveLength(1);
        expect(seen[0]).toContain(
            "did not start or gave no answer in 3 attempts (startup_timeout)",
        );
    });

    it("announces each persistent reason once and holds notices until a listener exists", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}));
        announcer.refused("unsupported_install_layout", null);
        announcer.refused("starting", "wait_and_retry");
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.refused("unsupported_install_layout", null);
        announcer.refused("harness_unavailable", null);
        expect(seen).toHaveLength(2);
        expect(seen[0]).toContain("unsupported_install_layout");
        expect(seen[1]).toContain("harness_unavailable");
    });

    it("announces the storage notice once, queued until a listener exists", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}));
        announcer.storageUnavailable();
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        expect(seen).toEqual([STORAGE_UNAVAILABLE_NOTICE]);
        announcer.storageUnavailable();
        expect(seen).toEqual([STORAGE_UNAVAILABLE_NOTICE]);
        expect(seen[0]).toContain("its daemon is running, but its memory store did not open");
        expect(seen[0]).toContain("`eidnara daemon doctor`, and find the `store open failed` line");
        expect(seen[0]).toContain(
            "The Memory Store reset in section 5 of https://github.com/ahrav/eidnara/blob/main/docs/",
        );
        expect(seen[0]).toContain(
            "applies to a store created under an earlier baseline and discards the Memory Store's " +
                "stored memories for every project.",
        );
        expect(STORAGE_UNAVAILABLE_NOTICE.length).toBeLessThanOrEqual(512);
    });

    it("announces the Kernel notice once and says what is in reach", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}));
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.kernelUnsupported();
        announcer.kernelUnsupported();
        expect(seen).toEqual([KERNEL_UNSUPPORTED_NOTICE]);
        expect(seen[0]).toContain("(kernel_unavailable: store_unsupported)");
        expect(seen[0]).toContain("`eidnara daemon doctor` shows the store's state");
        expect(seen[0]).toContain("Section 5 of https://github.com/ahrav/eidnara/blob/main/docs/");
    });

    it("lets no listener that rejects or throws reach the demand or the process", async () => {
        const rejections: unknown[] = [];
        const onRejection = (reason: unknown): void => {
            rejections.push(reason);
        };
        process.on("unhandledRejection", onRejection);
        try {
            const heard: string[] = [];
            const rejects = async (notice: string): Promise<void> => {
                heard.push(notice);
                throw new Error("no toast");
            };
            const throws = (notice: string): void => {
                heard.push(notice);
                throw new Error("no toast");
            };
            for (const listener of [rejects, throws]) {
                const announcer = createStartRefusalAnnouncer(() => ({}));
                announcer.kernelUnsupported();
                announcer.listen(listener);
                announcer.storageUnavailable();
                announcer.refused("harness_unavailable", null);
            }
            await Bun.sleep(10);
            expect(rejections).toEqual([]);
            expect(heard).toHaveLength(6);
            expect(heard.slice(0, 2)).toEqual([
                KERNEL_UNSUPPORTED_NOTICE,
                STORAGE_UNAVAILABLE_NOTICE,
            ]);
        } finally {
            process.off("unhandledRejection", onRejection);
        }
    });

    it("reports only a daemon-reported unavailable store through onStorageUnavailable", async () => {
        const dir = root();
        const started = { ok: true, reason: "started", remediation: null };
        const outcomes = [
            { result: started, storage: "ready", storageReported: true },
            { result: started, storage: "starting", storageReported: true },
            { result: started, storage: null },
            { result: started, storage: "unavailable", storageReported: false },
            {
                result: {
                    ok: false,
                    state: "stopped",
                    reason: "harness_unavailable",
                    remediation: null,
                },
                storage: null,
            },
            { result: started, storage: "unavailable", storageReported: true },
        ];
        const demands = outcomes.length;
        const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            demandStart: async () => outcomes.shift(),
        } as never);
        const events: string[] = [];
        try {
            await withProcessEnv({ HOME: dir, XDG_DATA_HOME: join(dir, "data") }, async () => {
                const start = createLazyManagedDemandStart({
                    declaringModuleUrl: pathToFileURL(join(dir, "dist", "index.js")).href,
                    parentPackageName: "@eidnara/opencode",
                    onRefusal: (reason, _remediation, _attempt, state) =>
                        events.push(`refused:${reason}:${state}`),
                    onStorageUnavailable: () => events.push("storage_unavailable"),
                });
                for (let demand = 0; demand < demands; demand += 1) {
                    await start({ origin: "managed-default", capability: "context" });
                }
            });
        } finally {
            policy.mockRestore();
        }
        expect(outcomes).toEqual([]);
        expect(events).toEqual(["refused:harness_unavailable:stopped", "storage_unavailable"]);
    });

    it("reports a refused managed start through onRefusal", async () => {
        const dir = root();
        const reasons: string[] = [];
        const saved = process.env.XDG_DATA_HOME;
        process.env.XDG_DATA_HOME = join(dir, "data");
        try {
            const start = createLazyManagedDemandStart({
                declaringModuleUrl: pathToFileURL(join(dir, "dist", "index.js")).href,
                parentPackageName: "@eidnara/opencode",
                onRefusal: (reason) => reasons.push(reason),
            });
            const outcome = await start({ origin: "managed-default", capability: "context" });
            expect(outcome.ok).toBe(false);
            expect(reasons).toEqual([outcome.reason]);
        } finally {
            if (saved === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = saved;
        }
    });

    it("reports an inadmissible selector that refuses the startup envelope", async () => {
        const dir = root();
        const reasons: string[] = [];
        await withProcessEnv(
            {
                HOME: dir,
                AWS_PROFILE: "corp",
                AWS_REGION: undefined,
                XDG_DATA_HOME: join(dir, "data"),
            },
            async () => {
                const start = createLazyManagedDemandStart({
                    declaringModuleUrl: pathToFileURL(join(dir, "dist", "index.js")).href,
                    parentPackageName: "@eidnara/opencode",
                    onRefusal: (reason) => reasons.push(reason),
                });
                await expect(
                    start({ origin: "managed-default", capability: "context" }),
                ).rejects.toMatchObject({ code: "harness_unavailable" });
            },
        );
        expect(reasons).toEqual(["harness_unavailable"]);
    });
});
