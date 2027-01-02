import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { createLazyManagedDemandStart, runnerLeftOut } from "../../hooks/context/module-transport";
import { leaveLink, linkedSentence } from "../../testing/linked-directory";
import { UPDATED_SENTENCE } from "../../testing/updated-package";
import { _resetProcessAwsSourceForTesting } from "../host-client/aws-source";
import * as logger from "../logger";
import { MAX_NOTICE_WORDS, wordsIn } from "../notice-limit";
import connections from "./__fixtures__/connections.json";
import { isPersistentStartRefusal, remediationForReason } from "./contract";
import * as hostLifecycle from "./index";
import { linkObstacle, startObstacle } from "./policy";
import {
    adviceBeside,
    CONNECTIONS_FULL_NOTICE,
    createStartRefusalAnnouncer,
    credentialProcessProfile,
    KERNEL_UNAVAILABLE_NOTICE,
    KERNEL_UNSUPPORTED_NOTICE,
    managedStartNotice,
    NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE,
    STORAGE_UNAVAILABLE_NOTICE,
} from "./start-notice";
import { setSessionOutdated } from "./unconfirmed-daemon";

const roots: string[] = [];
const root = (): string => {
    const dir = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-start-notice-")));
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
        const notice = managedStartNotice("harness_unavailable", null, awsEnv(chain, "dev"), "pi");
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
        const harness = managedStartNotice("harness_unavailable", null, env, "pi");
        expect(harness).toContain("Eidnara is off");
        expect(harness).toContain(
            'AWS profile "midway" supplies credentials through credential_process',
        );
        expect(harness).not.toContain("static-key profiles");
        expect(harness).toContain(
            "role profiles, including a role whose source profile holds static keys",
        );
        expect(managedStartNotice("unsupported_install_layout", null, {}, "pi")).toContain(
            "install the tarballs of the release into one directory",
        );
        expect(
            managedStartNotice("native_payload_missing", "reinstall_eidnara", {}, "pi"),
        ).toContain("Suggested fix: reinstall eidnara.");
    });

    it("names how to replace the daemon and no other fix where a daemon that is not confirmed as ours runs", () => {
        const seen: [notice: string, logged: string][] = [];
        for (const [state, reason, remediation, said] of [
            ["running", "native_payload_invalid", "reinstall_eidnara", true],
            ["running", "incompatible_daemon", "align_versions", true],
            ["running", "authentication_failed", "inspect_daemon_process", false],
            ["stopped", "native_payload_invalid", "reinstall_eidnara", false],
            [undefined, "native_payload_invalid", "reinstall_eidnara", false],
        ] as const) {
            const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
            announcer.listen((notice, logged) => seen.push([notice, logged]));
            announcer.refused(reason, remediation, undefined, state);
            const [notice, logged] = seen.pop() ?? [];
            if (said) {
                // A stop serves each update, so the text that a user reads in passing has that way alone.
                expect(notice).toBe(
                    `Eidnara is off in this process (${reason}). The daemon that runs is not confirmed as this install's, as after an update. ` +
                        "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. " +
                        "If this comes back and you use two harnesses, install the same release for both. Eidnara's log has the rest.",
                );
                expect(logged).toBe(
                    `Eidnara is off in this process (${reason}). The daemon that runs is not confirmed as this install's. ` +
                        "It can be from before an upgrade. Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` " +
                        "with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. " +
                        "If you updated Pi or OpenCode, or the restart answers `harness_unavailable`, run `eidnara daemon stop` instead. Then open the harness. If this comes back " +
                        "and you use two harnesses, install the same release for both.",
                );
            } else {
                expect(notice).toContain(`Suggested fix: ${remediation.replaceAll("_", " ")}.`);
                expect(notice).not.toContain("daemon stop");
            }
        }
    });

    it("says that the daemon serves as many terminals as it can, once", () => {
        const seen: string[] = [];
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        announcer.listen((notice) => seen.push(notice));
        const remediation = remediationForReason("connections_full");
        for (let i = 0; i < 2; i++)
            announcer.refused("connections_full", remediation, {}, "running");
        expect(seen).toEqual([
            "Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). " +
                "Close another terminal, wait half a minute, and send your next message here.",
        ]);
        // The daemon's test holds the fixture to its limit.
        const readme = readFileSync(join(import.meta.dir, "../../../../cli/README.md"), "utf8");
        const { in_words } = connections;
        expect(CONNECTIONS_FULL_NOTICE).toContain(`already serves ${in_words} terminals,`);
        expect(readme.replace(/\s+/g, " ")).toContain(
            `clients hold all ${in_words} of its connections`,
        );
    });

    it("prefers the native harness remediation over the AWS profile hint", () => {
        const env = awsEnv("[profile midway]\ncredential_process = ada\n", "midway");
        const notice = managedStartNotice(
            "harness_unavailable",
            "restart_with_supported_harness",
            env,
            "pi",
        );
        expect(notice).toContain("Suggested fix: restart with supported harness.");
        expect(notice).not.toContain("credential_process");
        expect(managedStartNotice("harness_unavailable", null, env, "pi")).toContain(
            'AWS profile "midway" supplies credentials through credential_process',
        );
    });

    it("explains an inadmissible AWS source selection", () => {
        for (const [env, said] of [
            [{ HOME: "/home/u" }, "(AWS_REGION: missing). Set AWS_REGION, or unset AWS_PROFILE."],
            [
                { HOME: "/home/u", AWS_REGION: "" },
                "(AWS_REGION: empty). Set AWS_REGION, or unset AWS_PROFILE.",
            ],
            [
                { HOME: "home", AWS_REGION: "eu-west-1" },
                "(HOME: home_not_absolute). Correct it, or unset AWS_PROFILE.",
            ],
        ] as const) {
            const chosen = { ...env, AWS_PROFILE: "corp" };
            const notice = managedStartNotice("harness_unavailable", null, chosen, "pi");
            expect(notice).toContain(`The AWS source selection is not admissible ${said}`);
        }
    });

    it("stays silent for a compatibility probe that missed its budget after a start", () => {
        expect(isPersistentStartRefusal("native_probe_unavailable")).toBe(false);
        expect(isPersistentStartRefusal("startup_timeout")).toBe(false);
        expect(isPersistentStartRefusal("lifecycle_busy")).toBe(false);
        expect(isPersistentStartRefusal("unsupported_install_layout")).toBe(true);
        expect(isPersistentStartRefusal("harness_unavailable")).toBe(true);
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.refused("native_probe_unavailable", "run_daemon_restart");
        expect(seen).toEqual([]);
    });

    it("writes a fact for each reason that it announces", () => {
        const facts = spyOn(logger, "logFact");
        try {
            const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
            announcer.refused("startup_timeout", null);
            for (const _ of [1, 2]) announcer.refused("harness_unavailable", null);
            expect(facts.mock.calls).toEqual([
                ["start_refused", { reason: "harness_unavailable" }],
            ]);
        } finally {
            facts.mockRestore();
        }
    });

    it("announces a timeout reason once it repeats", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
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
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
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
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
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

    it("says once that the user's connection file is not there, the path shown escaped and not logged", () => {
        // Written by hand. Half a minute is the longest pause of the transport between two dials.
        const said =
            "Eidnara is off in this process: the file that host.connection_file names is not there, so messages go out " +
            "without Eidnara. Start its daemon, wait half a minute, and send the next one. Or take that setting out and " +
            "open the harness again.";
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        const seen: [string, string][] = [];
        announcer.listen((notice, logged) => seen.push([notice, logged]));
        // Pi writes a notice to the terminal as it is.
        for (const file of ["/srv/\u001b[2Khost.json", "/srv/other.json"])
            announcer.connectionFileAbsent(file);
        expect(seen).toEqual([[`${said} The file: /srv/\\u001b[2Khost.json`, said]]);
    });

    it("names a data root that is too long, how long it is and what to set, by its bytes", () => {
        const root = `/net/server/homes/${"ü".repeat(30)}/jm/.local/share`;
        const text = startObstacle("data_dir_too_long", root);
        expect(text).toStartWith(
            `Eidnara's data root '${root}', as it is behind every link, has 94 bytes, `,
        );
        expect(text).toContain(" and 84 are the most: ");
        expect(text).toContain(
            " Set XDG_DATA_HOME to a shorter absolute path wherever the harness and ",
        );
    });

    it("shows the directory that keeps the daemon from starting, and logs the notice without it", () => {
        for (const listening of [true, false]) {
            const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
            const seen: [string, string][] = [];
            const listen = (): void =>
                announcer.listen((notice, logged) => seen.push([notice, logged]));
            if (listening) listen();
            const obstacle = startObstacle("data_dir_insecure", "/srv/\u001b[2Kdata");
            announcer.refused(
                "data_dir_insecure",
                "secure_data_directory",
                undefined,
                undefined,
                obstacle,
            );
            if (!listening) listen();
            const lead =
                "Eidnara is off in this process: its daemon did not start (data_dir_insecure).";
            const step = "Suggested fix: secure data directory.";
            const remedy = "Run `eidnara doctor --harness pi` for details.";
            // Pi writes a notice to the terminal as it is.
            const shown = obstacle?.replaceAll("\u001b", "\\u001b");
            expect(shown).toContain("'/srv/\\u001b[2Kdata'");
            expect(seen).toEqual([
                [`${lead} ${step} ${shown} ${remedy}`, `${lead} ${step} ${remedy}`],
            ]);
        }

        // A new install would meet the same closed directory, so the notice advises no reinstall. The notice for a damaged package keeps that advice.
        for (const [obstacle, reinstall] of [
            ["What its step knew.", false],
            [undefined, true],
        ] as const) {
            const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
            const seen: string[] = [];
            announcer.listen((notice, logged) => seen.push(notice, logged));
            announcer.refused(
                "native_payload_invalid",
                "reinstall_eidnara",
                undefined,
                undefined,
                obstacle,
            );
            expect(seen.map((text) => text.includes("reinstall"))).toEqual([reinstall, reinstall]);
        }
    });

    it("says of a refused start what its step knew, with a command that shows where and the rule", () => {
        const directory = "/srv/it's here/eidnara/host-bootstrap/0.1.0";
        const quoted = "'/srv/it'\\''s here/eidnara/host-bootstrap/0.1.0'";
        const shows = (...paths: string[]) =>
            `\`namei -l ${paths.join(" ")}\` shows owners, modes and links.`;
        for (const fault of ["it belongs to user id 0", "EACCES: permission denied"]) {
            const staged = startObstacle("native_payload_invalid", "/srv/it's here", {
                directory,
                fault,
            });
            expect(staged).toStartWith(
                `Eidnara cannot put its launcher into ${quoted}: ${fault}. ${shows(quoted)} `,
            );
            // Whose directory it is stands in the fault. No text gives a command that changes an owner.
            expect(staged).not.toContain("chown");
        }

        // A directory of ours that is refused as it stands has the host's word, and the same rule.
        const own = startObstacle("wedged", "/srv/it's here", { directory, fault: "it is open" });
        expect(own).toStartWith(
            `Eidnara cannot use ${quoted}: it is open. ${shows(quoted)} Eidnara's directories are right where they belong to you, you can write them, and nobody else can open or write them.`,
        );

        // A directory above ours that the step has looked at is named itself.
        const above = startObstacle("data_dir_insecure", "/srv/it's here", {
            directory: "/srv/it's here",
            fault: "EACCES: permission denied",
        });
        const at = "'/srv/it'\\''s here'";
        expect(above).toStartWith(
            `Eidnara cannot use ${at}: EACCES: permission denied. ${shows(at)} It and each directory above it `,
        );
        const counts = "group may write too if its id is your user id and you are not root.";
        const others = "writable for nobody else, unless it is sticky as /tmp is. ";
        expect(above).toEndWith(`${others}The ${counts}`);
        // One of ours keeps the bit from the private group too, wherever its name stands in the path.
        const strict = `${others}Above the first one named eidnara or .eidnara-coordination the ${counts}`;
        const ours = { directory: "/srv/data/eidnara/host-bootstrap", fault: "it is open" };
        expect(startObstacle("data_dir_insecure", "/srv/data", ours)).toEndWith(strict);
        // A mode at fault has its own command with the directory that was refused, ahead of the one that looks.
        for (const [reason, rest] of [
            ["data_dir_insecure", "It and each directory above it "],
            ["wedged", "Eidnara's directories are right "],
        ] as const)
            expect(
                startObstacle(reason, "/srv/it's here", {
                    directory: "/srv/it's here",
                    fault: "other users can write it",
                    cure: "chmod g-w",
                }),
            ).toStartWith(
                `Eidnara cannot use ${at}: other users can write it. \`chmod g-w ${at}\` takes that away. ${shows(at)} ${rest}`,
            );
        expect(startObstacle("data_dir_insecure", "/home/eidnara/data")).toContain(strict);

        const root = startObstacle("data_dir_insecure", "/srv/data");
        // The command stands ahead of the rule, so a notice that is cut still holds it.
        expect(root).toStartWith(
            `Eidnara refuses its data root '/srv/data' or a directory above it. ${shows("'/srv/data'")} ` +
                "Where a group may write one and must not, `chmod g-w <directory>` takes that away. " +
                "You must be able to open each. " +
                `Each must belong to you or to root, and be ${others}The ${counts} ` +
                "That does not hold for a directory with an access list of its own, which `getfacl` shows. ",
        );
        expect(root).toContain("A symbolic link among them is followed only where it belongs");
        expect(root).toEndWith("on the way to it no group may write.");
        // The three directories below the root whose refusal the host answers with `wedged`.
        const three = [
            "'/srv/data/.eidnara-coordination'",
            "'/srv/data/eidnara/lifecycle'",
            "'/srv/data/eidnara/run'",
        ];
        expect(startObstacle("wedged", "/srv/data")).toBe(
            `A daemon hangs, or one of Eidnara's own directories is not as it has to be. ${shows(...three)} ` +
                "Each of the three that exists is right where it belongs to you and nobody else can open or write it.",
        );

        // No directory is at fault for a damaged package or for any other reason, so there is no text beside the advice.
        for (const reason of ["native_payload_invalid", "insufficient_storage", "not_running"])
            expect(startObstacle(reason, "/srv/data")).toBeUndefined();
    });

    it("has the step, the place and the rule of a refused root among the 512 characters that a toast shows", () => {
        const holder = `/srv/${"d".repeat(195)}`;
        const fault = "others can write it, and it holds the link 'link'";
        const open = { directory: holder, fault: "other users can write it", cure: "chmod g-w" };
        const up = { directory: `${holder}/..`, fault: "its name goes up with `..`" };
        for (const [root, at, ...wanted] of [
            [
                `${holder}/link`,
                { directory: holder, fault },
                `'${holder}': ${fault}.`,
                "not in /tmp itself.",
            ],
            [`${holder}/link`, open, `${open.fault}. \`chmod g-w '${holder}'\` takes that away.`],
            [up.directory, up, `'${up.directory}': ${up.fault}.`],
        ] as const) {
            const obstacle = startObstacle("data_dir_insecure", root, undefined, at) ?? "";
            const notice = managedStartNotice(
                "data_dir_insecure",
                "secure_data_directory",
                {},
                "pi",
                1,
                undefined,
                obstacle,
            );
            const shown = notice.slice(0, 512);
            expect(shown).toContain("Suggested fix: secure data directory.");
            for (const text of wanted) expect(shown).toContain(text);
        }
        // Nothing stands behind a name that is wrong as it is spelled.
        const spelled = { directory: "/srv/..", fault: "its name goes up with `..`" };
        expect(startObstacle("data_dir_insecure", "/srv/..", undefined, spelled)).toBe(
            "Eidnara refuses its data root '/srv/..': its name goes up with `..`.",
        );
    });

    it("gives no command for a path that is not shown as it is", () => {
        // A path that spells an escape is shown as it is, and one that holds the character is not.
        const spelled = startObstacle("data_dir_insecure", "/srv/\\u00a0data");
        expect(spelled).toContain("`namei -l '/srv/\\u00a0data'`");
        for (const root of ["/srv/\u00a0data", "/srv/\tdata", "/srv/\u202edata"]) {
            const staging = { directory: root, fault: "x", cure: "chmod g-w" };
            for (const obstacle of [
                startObstacle("data_dir_insecure", root),
                startObstacle("wedged", root),
                startObstacle("data_dir_insecure", root, staging),
                startObstacle("native_payload_invalid", root, staging),
            ]) {
                expect(obstacle).not.toContain("namei");
                expect(obstacle).not.toContain("chmod g-w '");
                expect(obstacle).toContain("holds characters that cannot be shown");
            }
            // No command names the three directories, so the text does, with the root once.
            const own = startObstacle("wedged", root);
            expect(own).toContain(
                `Look at .eidnara-coordination, eidnara/lifecycle, eidnara/run below '${root}'.`,
            );
            expect(own?.split(root)).toHaveLength(2);
        }
    });

    it("announces the storage notice once, queued until a listener exists", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        announcer.storageUnavailable();
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        expect(seen).toEqual([STORAGE_UNAVAILABLE_NOTICE]);
        announcer.storageUnavailable();
        expect(seen).toEqual([STORAGE_UNAVAILABLE_NOTICE]);
        expect(seen[0]).toBe(
            "Eidnara is off in this process: its daemon is running, but its memory store did not open " +
                "(storage_unavailable). The `store open failed` line in ~/.local/share/.eidnara-coordination/eidnara.log " +
                "(or under $XDG_DATA_HOME) gives the kind of failure; once that is repaired, run `eidnara daemon " +
                "restart`. The Memory Store reset in section 5 of " +
                "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md moves one of an earlier " +
                "baseline aside: messages, summaries, prompts, notes; statements stay.",
        );
        expect(STORAGE_UNAVAILABLE_NOTICE.length).toBeLessThanOrEqual(512);
    });

    it("announces each Kernel notice once and says what is in reach", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.kernelRefused("store_unsupported");
        announcer.kernelRefused("store_unsupported");
        expect(seen).toEqual([KERNEL_UNSUPPORTED_NOTICE]);
        expect(seen[0]).toBe(
            "Eidnara's project memory is off: this build cannot use the Kernel store (kernel_unavailable: " +
                "store_unsupported). The `kernel store open failed` line in " +
                "~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME), or where a " +
                "host.connection_file daemon was started, names the file and the kind of failure. If it offers an empty " +
                "store, the Kernel reset in section 5 of " +
                "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md has the steps; it gives up " +
                "the stored statements.",
        );

        announcer.kernelRefused("store_unavailable");
        announcer.kernelRefused("store_unavailable");
        announcer.kernelRefused("store_unsupported");
        expect(seen.slice(1)).toEqual([KERNEL_UNAVAILABLE_NOTICE]);
        expect(seen[1]).toBe(
            "Eidnara's project memory is off: the Kernel store could not be opened or read (kernel_unavailable: " +
                "store_unavailable). `eidnara daemon doctor` shows its state. Where the store did not open, the `kernel " +
                "store open failed` line in ~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME) " +
                "names the file and the kind of failure: check that file, its disk and what else holds the store, then " +
                "run `eidnara daemon restart`. For a host.connection_file daemon, do this where it was started.",
        );
        for (const notice of seen) expect(notice.length).toBeLessThanOrEqual(512);
    });

    it("points at a link and not at a reset where a store did not open, and logs no path", () => {
        const dataRoot = join(root(), "da\u00a0ta");
        const env = { XDG_DATA_HOME: dataRoot };
        let looks = 0;
        const environment = () => {
            looks += 1;
            return env;
        };
        const announcer = createStartRefusalAnnouncer(environment, "pi");
        const seen: string[] = [];
        const logged: string[] = [];
        announcer.listen((notice, line) => {
            seen.push(notice);
            logged.push(line);
        });
        const place = "eidnara/context";
        leaveLink(join(dataRoot, place), join(root(), "disk"));
        announcer.storageUnavailable();
        announcer.kernelRefused("store_unavailable");
        announcer.kernelRefused("store_unsupported");
        // Each pass of a session raises it again, and nothing is looked at for one that is told.
        const before = looks;
        announcer.storageUnavailable();
        announcer.kernelRefused("store_unavailable");
        expect(looks).toBe(before);
        // The path is escaped as it is shown, so no command holds it.
        const shown = dataRoot.replace("\u00a0", "\\u00a0");
        const link = linkedSentence(shown, place, { isShown: false, isNotice: true });
        expect(seen).toEqual([
            "Eidnara is off in this process: its daemon is running, but its memory store did not open " +
                `(storage_unavailable). ${link} Then open the harness again.`,
            "Eidnara's project memory is off: the Kernel store could not be opened or read " +
                `(kernel_unavailable: store_unavailable). ${link} Then open the harness again.`,
            KERNEL_UNSUPPORTED_NOTICE,
        ]);
        // The directories of a daemon that `host.connection_file` names are not these.
        const named = createStartRefusalAnnouncer(() => env, "pi");
        named.listen((notice) => void seen.push(notice));
        named.kernelRefused("store_unavailable", true);
        expect(seen.at(-1)).toBe(KERNEL_UNAVAILABLE_NOTICE);
        expect(logged).toEqual([
            STORAGE_UNAVAILABLE_NOTICE,
            KERNEL_UNAVAILABLE_NOTICE,
            KERNEL_UNSUPPORTED_NOTICE,
        ]);
    });

    // OpenCode clips at 512 characters what stands behind the doctor's sentence, and a data root has 84 bytes at the most.
    it("fits the steps for a link into each notice, whatever the length of the data root", () => {
        const notices = (dataRoot: string, place: string): string[] => {
            leaveLink(join(dataRoot, place), join(dataRoot, "disk"));
            const isNotice = true;
            const link = linkObstacle(dataRoot, undefined, isNotice);
            const seen: string[] = [];
            const announcer = createStartRefusalAnnouncer(
                () => ({ XDG_DATA_HOME: dataRoot }),
                "pi",
            );
            announcer.listen((notice) => void seen.push(notice));
            announcer.storageUnavailable();
            announcer.kernelRefused("store_unavailable");
            for (const reason of ["wedged", ...Array(3).fill("startup_timeout")])
                announcer.refused(reason, null, undefined, "stopped", link);
            return seen;
        };
        const LINKED = "it is a symbolic link";
        const base = root();
        const long = join(base, "d".repeat(Math.max(1, 84 - base.length - 1)));
        for (const dataRoot of [join(base, "data"), long, join(base, "it's here")])
            for (const place of [
                "eidnara",
                "eidnara/context",
                "eidnara/context/kernel/artifacts/objects",
                "eidnara/model_execution/runs",
            ]) {
                const seen = notices(dataRoot, place);
                rmSync(dataRoot, { recursive: true });
                expect(seen).toHaveLength(4);
                // The Memory Store's notice names no link of the Kernel's, and neither one of a model's runs.
                const keeps = [/^eidnara(\/context)?$/, /^eidnara(\/context.*)?$/].map((of) =>
                    of.test(place),
                );
                expect(seen.slice(0, 2).map((notice) => notice.includes(LINKED))).toEqual(keeps);
                const steps = place === "eidnara" ? "put the directory back." : "if you moved it.";
                for (const notice of seen) {
                    const clipped = notice.replace(
                        " Run `eidnara doctor --harness pi` for details.",
                        "",
                    );
                    const fits = [wordsIn(notice) <= MAX_NOTICE_WORDS, clipped.length <= 512];
                    expect([place, ...fits]).toEqual([place, true, true]);
                    if (notice.includes("did not start")) expect(notice).toContain(steps);
                }
            }
    });

    it("names a link to a session whose start was refused, with no advice beside it and ahead of an update", () => {
        const link = linkedSentence("/srv/data", "eidnara", { isNotice: true });
        const aws = awsEnv("[profile corp]\ncredential_process = /bin/true\n", "corp");
        const ofAws = managedStartNotice("harness_unavailable", null, aws, "pi");
        expect(ofAws).toContain("credential_process");
        setSessionOutdated(true);
        try {
            for (const [state, reason, env] of [
                ["wedged", "wedged", aws],
                ["stopped", "native_payload_invalid", aws],
                ["running", "native_payload_invalid", aws],
                ["stopped", "harness_unavailable", aws],
                ["unavailable", "harness_unavailable", aws],
            ] as const) {
                const announcer = createStartRefusalAnnouncer(() => env, "pi");
                const seen: string[] = [];
                const logged: string[] = [];
                announcer.listen((notice, line) => {
                    seen.push(notice);
                    logged.push(line);
                });
                announcer.refused(reason, remediationForReason(reason), undefined, state, link);
                const lead = `Eidnara is off in this process: its daemon did not start (${reason}).`;
                const remedy = "Run `eidnara doctor --harness pi` for details.";
                // What is wrong with the AWS settings is a cause of its own, and the two are too long for one notice.
                const said = state === "unavailable" ? ofAws : `${lead} ${link} ${remedy}`;
                expect(seen).toEqual([said]);
                expect(wordsIn(said)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
                expect(logged).toHaveLength(1);
                expect(logged[0]).toStartWith(lead);
                expect(logged[0]).not.toContain("/srv/data");
            }
        } finally {
            setSessionOutdated(false);
        }
    });

    it("keeps the advice beside a path that holds the words of a link's sentence, and not beside a link", () => {
        const words = "it is a symbolic link, and Eidnara needs the directory itself here.";
        const advice = "set_data_directory";
        for (const reason of ["data_dir_too_long", "unsupported_filesystem"])
            expect(adviceBeside(reason, advice, startObstacle(reason, `/srv/${words}/data`))).toBe(
                advice,
            );
        const dataRoot = join(root(), `it's here: ${words}`);
        leaveLink(join(dataRoot, "eidnara/context"), join(root(), "disk"));
        const link = linkObstacle(dataRoot) ?? "";
        expect(link).toStartWith("Eidnara cannot use '/");
        expect(link).toContain("/it'\\''s here: it is a symbolic");
        expect(link).toContain("run `eidnara daemon stop` with its HOME and XDG_DATA_HOME, then");
        expect(adviceBeside("wedged", "inspect_daemon_process", link)).toBeNull();
    });

    it("announces a named daemon of another build once", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        announcer.foreignDaemon();
        announcer.foreignDaemon();
        expect(seen).toEqual([NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE]);
        expect(seen[0]).toContain("host.connection_file names is of another build");
    });

    it("tells a damaged package behind the daemon of another install, though both have one reason", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        const seen: string[] = [];
        announcer.listen((notice) => seen.push(notice));
        for (const state of ["running", "stopped", "running", "stopped"])
            announcer.refused("native_payload_invalid", "reinstall_eidnara", undefined, state);
        expect(seen).toHaveLength(2);
        expect(seen[0]).toContain("eidnara daemon stop");
        expect(seen[1]).toContain("Suggested fix: reinstall eidnara.");
    });

    it("says once that Eidnara was updated while the session was open, with and without a daemon that runs", () => {
        setSessionOutdated(true);
        try {
            for (const [states, first, second] of [
                [["stopped", "running"], "native_payload_invalid", "incompatible_daemon"],
                [["running", "stopped"], "incompatible_daemon", "native_payload_invalid"],
            ] as const) {
                const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
                const seen: string[] = [];
                announcer.listen((notice, logged) => seen.push(notice, logged));
                for (const state of states)
                    for (const reason of [first, second])
                        announcer.refused(reason, "reinstall_eidnara", undefined, state, "a path");
                const said = `Eidnara is off in this process (${first}). ${UPDATED_SENTENCE}`;
                expect(seen).toEqual([said, said]);
                // A reason of another kind keeps its own notice.
                announcer.refused("insufficient_storage", "free_disk_space", undefined, "stopped");
                expect(seen.at(-1)).toContain("did not start (insufficient_storage)");
            }
        } finally {
            setSessionOutdated(false);
        }
    });

    it("names a reset by a heading of the document that it sends the user to", () => {
        const document = readFileSync(
            new URL("../../../../../docs/memory-reviewer-operations.md", import.meta.url),
            "utf8",
        );
        const section = document.slice(document.indexOf("\n## 5."), document.indexOf("\n## 6."));
        for (const [notice, reset] of [
            [STORAGE_UNAVAILABLE_NOTICE, "Memory Store reset"],
            [KERNEL_UNSUPPORTED_NOTICE, "Kernel reset"],
        ] as const) {
            expect(notice).toContain(` ${reset} in section 5 of `);
            expect(section).toContain(`\n### ${reset}\n`);
            expect(notice.length).toBeLessThanOrEqual(512);
        }
    });

    it("announces a Kernel notice beside a start refusal of the same reason, in either order", () => {
        const start = (a: ReturnType<typeof createStartRefusalAnnouncer>) =>
            a.refused("store_unavailable", null);
        const kernel = (a: ReturnType<typeof createStartRefusalAnnouncer>) =>
            a.kernelRefused("store_unavailable");
        for (const order of [
            [start, kernel],
            [kernel, start],
        ]) {
            const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
            const seen: string[] = [];
            announcer.listen((notice) => seen.push(notice));
            for (const announce of [...order, ...order]) announce(announcer);
            expect(seen).toHaveLength(2);
            expect(seen).toContain(managedStartNotice("store_unavailable", null, {}, "pi"));
            expect(seen).toContain(KERNEL_UNAVAILABLE_NOTICE);
        }
    });

    it("tells once of the daemon's network settings, though each start finds them so", () => {
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        const seen: string[] = [];
        announcer.network("the first start's notice");
        announcer.network("the second start's notice");
        announcer.listen((notice) => seen.push(notice));
        expect(seen).toEqual(["the first start's notice"]);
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
                const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
                announcer.kernelRefused("store_unsupported");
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
        const started = { ok: true, reason: "started", remediation: null, checks: [] };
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
            {
                result: {
                    ...started,
                    checks: [{ id: "artifact.harness_copy", reason: "harness_copy_unwritable" }],
                },
                storage: "ready",
            },
            { result: started, storage: "ready" },
        ];
        const demands = outcomes.length;
        const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            demandStart: async () => outcomes.shift(),
            obstacle: ({ reason }: { reason: string }) => `what ${reason} knew`,
        } as never);
        const events: string[] = [];
        const leftOut: (string | undefined)[] = [];
        try {
            await withProcessEnv({ HOME: dir, XDG_DATA_HOME: join(dir, "data") }, async () => {
                const start = createLazyManagedDemandStart({
                    declaringModuleUrl: pathToFileURL(join(dir, "dist", "index.js")).href,
                    parentPackageName: "@eidnara/opencode",
                    onRefusal: (reason, _remediation, _attempt, state, obstacle) =>
                        events.push(`refused:${reason}:${state}`, `${obstacle}`),
                    onStorageUnavailable: () => events.push("storage_unavailable"),
                });
                for (let demand = 0; demand < demands; demand += 1) {
                    await start({ origin: "managed-default", capability: "context" });
                    leftOut.push(runnerLeftOut());
                }
            });
        } finally {
            policy.mockRestore();
        }
        expect(outcomes).toEqual([]);
        expect(events).toEqual([
            "refused:harness_unavailable:stopped",
            "what harness_unavailable knew",
            "storage_unavailable",
        ]);
        expect(leftOut.slice(-2)).toEqual(["harness_copy_unwritable", undefined]);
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

    it("hands on a link of a refused managed start in the form of a notice", async () => {
        const env = { XDG_DATA_HOME: join(root(), "data") };
        leaveLink(join(env.XDG_DATA_HOME, "eidnara/context"), join(root(), "disk"));
        const refusing = new hostLifecycle.HostLifecyclePolicy({
            env,
            launchTarget: null,
            bootstrapFailure: "native_payload_invalid",
        });
        const made = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(refusing);
        const known: (string | undefined)[] = [];
        try {
            const start = createLazyManagedDemandStart({
                declaringModuleUrl: import.meta.url,
                parentPackageName: "@eidnara/opencode",
                startedEnvironment: () => ({}),
                onRefusal: (_reason, _remediation, _attempt, _state, obstacle) =>
                    known.push(obstacle),
            });
            await start({ origin: "managed-default", capability: "context" });
        } finally {
            made.mockRestore();
        }
        const isNotice = true;
        const link = linkedSentence(env.XDG_DATA_HOME, "eidnara/context", { isNotice });
        expect(known).toEqual([link]);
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
