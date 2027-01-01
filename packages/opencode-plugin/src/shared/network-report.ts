import { bedrockBeyond, type ShownEndpoint } from "./bedrock";
import { providerRowEntries } from "./host-client/credential-fingerprint";
import {
    EXTRA_CA_VARIABLE,
    isProxyBypass,
    MAX_BYPASS_BYTES,
    PROXY_VARIABLES,
} from "./host-lifecycle/network-settings";
import type { AwsCredentialsHealth } from "./source-health";

/** Why a setting reaches no child, as `LeftOut` of `crates/host-runtime/src/model_execution/network.rs` says it. */
const REASONS = {
    value_too_long: "its value is longer than 4 KiB",
    path_not_absolute: "its path is not absolute",
    file_missing: "the file is not there",
    file_unreadable: "the file cannot be read",
    file_too_large: "the file, or the copy of its certificates, is larger than 512 KiB",
    not_certificates: "the file holds no certificate",
    copy_failed: "the daemon's copy could not be written",
    no_room: "it does not fit beside what else the start hands to the daemon",
} as const;

export type NetworkLeftOut = keyof typeof REASONS;

function omittedSetting([name, reason]: readonly [string, NetworkLeftOut]): string {
    const explanation =
        isProxyBypass(name) && reason === "value_too_long"
            ? `its value is longer than ${MAX_BYPASS_BYTES / 1024} KiB`
            : REASONS[reason];
    return `${name} (${reason}): ${explanation}`;
}

/** The names of the user's network settings that the daemon was started with, and those that were left out. It holds no value. */
export interface NetworkReport {
    readonly taken: readonly string[];
    readonly left_out: Readonly<Record<string, NetworkLeftOut>>;
}

const NAMES: ReadonlySet<string> = new Set([...PROXY_VARIABLES, EXTRA_CA_VARIABLE]);
const PROXY_NAMES: readonly string[] = PROXY_VARIABLES.filter((name) => !isProxyBypass(name));
const AND = new Intl.ListFormat("en-GB");
const MAX_NOTICE_CHARS = 512;
const RESTART = "Close every harness, run `eidnara daemon stop`, and start again.";
const DOCTOR = "See `eidnara daemon doctor`.";
const PI_PROXY_GUIDANCE =
    "with only ALL_PROXY, Pi uses it for Bedrock and Codex; set HTTPS_PROXY for its other model calls";
const PROXY_LACKING =
    "the daemon's model calls do not get this terminal's proxy and can fail where the network needs one";
const PROXY_BEYOND =
    "when this session's history is folded, it can go through the daemon's proxy, and this terminal sets none";
const CERTIFICATES_LEAD = `Eidnara's daemon started without the certificates of ${EXTRA_CA_VARIABLE} (`;
const DIFFERENCE_LEAD =
    "Eidnara's daemon was started with other network settings than this terminal: ";

/** What follows for a session where the daemon lacks a setting that its harness has, and where it has one beyond. */
const DIFFERENCES: readonly {
    what: string;
    names: readonly string[];
    lacking: string;
    beyond: string;
}[] = [
    {
        what: "a proxy setting",
        names: PROXY_NAMES,
        lacking: PROXY_LACKING,
        beyond: PROXY_BEYOND,
    },
    {
        what: "certificates",
        names: [EXTRA_CA_VARIABLE],
        lacking:
            "the daemon's model calls do not trust this terminal's certificates and can fail where the network needs them",
        beyond: "the calls that fold this session's history trust certificates that this terminal does not name",
    },
];

/** The closed block of `host.status`, or `null` for anything else. */
export function parseNetworkReport(value: unknown): NetworkReport | null {
    if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
    const { taken, left_out, ...rest } = value as Record<string, unknown>;
    if (Object.keys(rest).length > 0 || !Array.isArray(taken)) return null;
    if (left_out === null || typeof left_out !== "object" || Array.isArray(left_out)) return null;
    const known = (name: unknown): boolean => typeof name === "string" && NAMES.has(name);
    const reasons = Object.entries(left_out);
    if (!taken.every(known) || taken.length > NAMES.size) return null;
    if (
        !reasons.every(
            ([name, reason]) =>
                known(name) && typeof reason === "string" && Object.hasOwn(REASONS, reason),
        )
    )
        return null;
    return { taken: taken as string[], left_out: left_out as NetworkReport["left_out"] };
}

/** What a user is told where the daemon's model calls do without the certificates that their environment names. */
export function certificatesNotice(reason: NetworkLeftOut): string {
    return (
        `${CERTIFICATES_LEAD}${reason}): ${REASONS[reason]}. ` +
        `Model calls trust the usual roots alone. Mend the file or the setting. ${RESTART}`
    );
}

/** Keeps the primary reason and doctor command when an optional detail does not fit. */
function withBeside(notice: string, detail: string | undefined, short: string): string {
    if (detail !== undefined) {
        const combined = `${notice} Beside that, ${detail}. ${DOCTOR}`;
        if (combined.length <= MAX_NOTICE_CHARS) return combined;
        const abbreviated = `${notice} ${short} ${DOCTOR}`;
        if (abbreviated.length <= MAX_NOTICE_CHARS) return abbreviated;
    }
    return `${notice} ${DOCTOR}`;
}

/** What a daemon told of the settings its model calls receive. A member that it did not tell is absent. */
export interface DaemonWay {
    readonly network?: NetworkReport;
    /** Where its Bedrock calls through Pi go. The calls for an OpenCode session take none of it. */
    readonly bedrock_endpoint?: ShownEndpoint;
}

/**
 * What a session of `harness` is told about differences between `daemon` and its startup `session` environment.
 * `undefined` where nothing is to be told. Network settings are compared by name, not value or actual route.
 * Certificates that were left out go first: the same steps mend both.
 */
export function networkNotice(
    daemon: DaemonWay,
    session: Readonly<Record<string, string | undefined>>,
    harness: "opencode" | "pi" | null,
    /** The environment as it is now, by which Pi calls Bedrock. */
    live: Readonly<Record<string, string | undefined>> = session,
): string | undefined {
    const report = daemon.network;
    const address =
        harness === "pi" ? bedrockBeyond(daemon.bedrock_endpoint, [session, live]) : undefined;
    const held = new Set(report?.taken ?? []);
    const daemonProxy = PROXY_NAMES.some((name) => held.has(name));
    const terminalProxy = PROXY_NAMES.some((name) => session[name]);
    const omitted = report === undefined ? [] : Object.entries(report.left_out);
    const bypass = daemonProxy ? omitted.find(([name]) => isProxyBypass(name)) : undefined;
    const certificates = report?.left_out[EXTRA_CA_VARIABLE];
    if (certificates !== undefined) {
        const notice = certificatesNotice(certificates);
        const withBypass =
            bypass === undefined
                ? notice
                : `${notice} The daemon also left out ${omittedSetting(bypass)}.`;
        return withBeside(withBypass, address, "The Pi Bedrock address also differs.");
    }
    const proxy = terminalProxy ? omitted.find(([name]) => PROXY_NAMES.includes(name)) : undefined;
    const rejected = [bypass, proxy].filter((entry) => entry !== undefined);
    const follows = DIFFERENCES.flatMap(({ names, lacking, beyond }) => {
        if (rejected.length > 0 && names === PROXY_NAMES) return [];
        const here = names.some((name) => session[name]);
        const there = names.some((name) => held.has(name));
        if (report === undefined || here === there) return [];
        return [here ? lacking : beyond];
    });
    const details = address === undefined ? follows : [...follows, address];
    if (rejected.length > 0) {
        const state = daemonProxy
            ? terminalProxy
                ? bypass === undefined
                    ? "some of the daemon's model calls can go without this terminal's proxy"
                    : "the daemon's model calls can use the proxy for hosts that were to be left out"
                : PROXY_BEYOND
            : PROXY_LACKING;
        const why = rejected.map(omittedSetting).join("; ");
        const notice = `${DIFFERENCE_LEAD}${state}; the daemon left out ${why}. Correct the setting before starting it again. ${RESTART}`;
        const other =
            address === undefined
                ? "Other network settings also differ."
                : "The Pi Bedrock address also differs.";
        return withBeside(notice, details.length > 0 ? details.join("; ") : undefined, other);
    }
    if (details.length === 0) return undefined;
    const wording = (parts: readonly string[]) =>
        `${DIFFERENCE_LEAD}${parts.join("; ")}. ${DOCTOR} To give it this terminal's: ${RESTART}`;
    const proxies = PROXY_NAMES.filter((name) => (terminalProxy ? session[name] : held.has(name)));
    const guided =
        harness === "pi" &&
        report !== undefined &&
        daemonProxy !== terminalProxy &&
        proxies.every((name) => name.toUpperCase() === "ALL_PROXY");
    const short = address === undefined ? follows : [...follows, "the Pi Bedrock address differs"];
    const forms = guided ? [[...details, PI_PROXY_GUIDANCE], details, short] : [details, short];
    return forms.map(wording).find((notice) => notice.length <= MAX_NOTICE_CHARS) ?? wording(short);
}

/**
 * What a restart took from the daemon, whose status was `before` and which has the settings of the terminal with the
 * environment `shell` now, or `undefined` of nothing. An address that differs is not found.
 */
export function restartLoss(
    before: { aws_credentials?: AwsCredentialsHealth; network?: NetworkReport } | undefined,
    shell: Readonly<Record<string, string | undefined>>,
): string | undefined {
    const lost = DIFFERENCES.filter(
        ({ names }) =>
            names.some((name) => before?.network?.taken.includes(name)) &&
            !names.some((name) => shell[name]),
    ).map(({ what }) => what);
    const hadAwsKeys = before?.aws_credentials?.kind === "environment";
    if (hadAwsKeys && !providerRowEntries("amazon-bedrock", shell)) lost.push("AWS credentials");
    return lost.length === 0
        ? undefined
        : `The daemon had ${AND.format(lost)}; this terminal sets none. ` +
              "Stop it with `eidnara daemon stop`, and start it from a terminal or a harness that does.";
}

/** The title of a {@link networkNotice}, with which Eidnara is not off, or `undefined` of another notice. */
export function networkNoticeTitle(notice: string): string | undefined {
    if (notice.startsWith(CERTIFICATES_LEAD)) return "Eidnara's daemon lacks certificates";
    return notice.startsWith(DIFFERENCE_LEAD)
        ? "Eidnara's daemon has other network settings"
        : undefined;
}

/**
 * The lines of a doctor on the daemon's network settings. `shell` is the environment of the command: only the presence of
 * a name is compared, since the daemon tells no value.
 */
export function networkLines(
    report: NetworkReport,
    shell: Readonly<Record<string, string | undefined>>,
): string[] {
    const lines = [
        `Proxy and certificate settings of the daemon's model calls: ${report.taken.join(", ") || "none"}`,
    ];
    for (const [name, reason] of Object.entries(report.left_out)) {
        lines.push(
            name === EXTRA_CA_VARIABLE
                ? certificatesNotice(reason)
                : `The daemon started without ${omittedSetting([name, reason])}.`,
        );
    }
    const held = new Set([...report.taken, ...Object.keys(report.left_out)]);
    const here = [...NAMES].filter((name) => shell[name]);
    const missing = here.filter((name) => !held.has(name));
    const extra = report.taken.filter((name) => !shell[name]);
    if (missing.length > 0 || extra.length > 0) {
        const parts = [
            missing.length > 0
                ? `this terminal has ${missing.join(", ")} and the daemon has not`
                : "",
            extra.length > 0 ? `the daemon has ${extra.join(", ")} and this terminal has not` : "",
        ];
        lines.push(
            `The two differ: ${parts.filter(Boolean).join("; ")}. The daemon keeps what it was started with. ` +
                `To give it another setting: ${RESTART} Names are compared here, not values.`,
        );
    }
    return lines;
}
