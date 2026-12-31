/**
 *
 *
 */
import { getAdapter, getInstalledAdapters } from "../adapters";
import type { HarnessAdapter, HarnessKind } from "../adapters/types";
import { log, promptIO, selectMany, selectOne } from "./prompts";

type HarnessFlagResult =
    | { kind: "absent" }
    | { kind: "valid"; harness: HarnessKind }
    | { kind: "invalid"; value: string | null };

function parseHarnessFlag(argv: string[]): HarnessFlagResult {
    const idx = argv.indexOf("--harness");
    if (idx === -1) return { kind: "absent" };
    const value = argv[idx + 1];
    if (!value || value.startsWith("--")) return { kind: "invalid", value: null };
    if (value === "opencode" || value === "pi") {
        return { kind: "valid", harness: value };
    }
    return { kind: "invalid", value };
}

export interface ResolveOptions {
    /* */
    allowMulti: boolean;
    /* */
    verb: string;
}

/**
 *
 * Decision tree:
 */
export async function resolveAdaptersForCommand(
    argv: string[],
    options: ResolveOptions,
): Promise<HarnessAdapter[]> {
    const flag = parseHarnessFlag(argv);
    if (flag.kind === "valid") return [getAdapter(flag.harness)];
    if (flag.kind === "invalid") {
        throw new Error(
            flag.value === null
                ? "Missing value for --harness (expected opencode or pi)"
                : `Invalid --harness value: ${flag.value} (expected opencode or pi)`,
        );
    }

    const installed = getInstalledAdapters();

    if (installed.length > 1 && options.allowMulti && !promptIO.interactive) {
        const names = installed.map((adapter) => adapter.displayName).join(" and ");
        log.info(`There is no terminal to ask in, so each installed harness is taken: ${names}.`);
        return installed;
    }

    // A question that nobody can answer ends as a cancelled one, which does not say how to go on without a terminal.
    if (installed.length !== 1 && !promptIO.interactive) {
        const found =
            installed.length === 0
                ? "No supported harness was detected on PATH (opencode, pi)"
                : `${installed.map((adapter) => adapter.displayName).join(" and ")} are both installed`;
        const neither =
            installed.length === 0
                ? " A harness with tool access alone needs neither: `eidnara daemon status` says whether the daemon runs, and the README's section \"The gateway's tool mode\" gives the launch."
                : "";
        throw new Error(
            `${found}, and with no terminal nobody can say which one to ${options.verb}. Nothing was done. Name it with --harness opencode or --harness pi.${neither}`,
        );
    }

    if (installed.length === 0) {
        log.warn("No supported harness was detected on PATH (opencode, pi).");
        const pick = await selectOne(`Which harness do you want to ${options.verb}?`, [
            {
                label: "OpenCode",
                value: "opencode",
                hint: "@eidnara/opencode",
            },
            {
                label: "Pi",
                value: "pi",
                hint: "@eidnara/pi",
            },
        ]);
        return [getAdapter(pick as HarnessKind)];
    }

    if (installed.length === 1) {
        const only = installed[0];
        log.info(`Detected ${only.displayName} — using it for ${options.verb}.`);
        return [only];
    }

    // Multiple installed.
    if (options.allowMulti) {
        const picks = await selectMany(
            `Multiple harnesses detected — which to ${options.verb}?`,
            installed.map((a) => ({ label: a.displayName, value: a.kind })),
            installed.map((a) => a.kind),
        );
        if (picks.length === 0) {
            log.warn("No harness selected; nothing to do.");
            return [];
        }
        return picks.map((kind) => getAdapter(kind as HarnessKind));
    }

    const pick = await selectOne(
        `Multiple harnesses detected — which one to ${options.verb}?`,
        installed.map((a) => ({ label: a.displayName, value: a.kind })),
    );
    return [getAdapter(pick as HarnessKind)];
}
