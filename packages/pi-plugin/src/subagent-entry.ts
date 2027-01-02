/**
 * `PiSubagentRunner` loads this entry to register subagent tools.
 *
 * `PiSubagentRunner` loads this entry only in child Pi processes.
 * The subagent entry registers only Eidnara tools intended for subagents.
 *
 * `EIDNARA_PI_SUBAGENT=1` makes `./index.ts` return before registering its handlers.
 * Child Pi processes keep extension discovery enabled for provider models, but for one with a configured
 * allowlist and for the isolated retry, which run with `--no-extensions` and state no provider's address.
 * `EIDNARA_PI_SUBAGENT=1` prevents recursion by making the full entry return before registration.
 * The subagent entry is unguarded because child Pi processes must load its scoped tools.
 *
 * The full entry must not load in subagents because its handlers can recursively spawn subagents and alter subagent prompts.
 * The full entry injects project documentation, project memory, and session history into subagent prompts.
 *
 * `--no-session` children receive `eidnara_search`; `todowrite` only where configuration enables it.
 * `eidnara_search` provides read-only search over shared project memories.
 *
 * Hidden child sessions omit `eidnara_note` because they have no parent note ID.
 *
 * `PiSubagentRunner` starts child Pi processes with `EIDNARA_PI_SUBAGENT=1` and this entry's `--extension` path.
 *
 * Pi applies the per-agent `--tools` list to the complete registry.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import {
    configureManagedDemandStart,
    configurePrincipal,
    createLazyManagedDemandStart,
} from "@eidnara/opencode/hooks/context/module-transport";
import { goByInstallation } from "@eidnara/opencode/shared/earlier-installation";
import { setHarness } from "@eidnara/opencode/shared/harness";
import { installedManifestDigest } from "@eidnara/opencode/shared/host-lifecycle";
import { log } from "@eidnara/opencode/shared/logger";
import { piAddresses, watchAddresses } from "@eidnara/opencode/shared/provider-address";
import { calledModels, listedForSession } from "./called-models";
import { loadPiConfig } from "./config";
import { createPiKernelClientResolver } from "./kernel-client-pi";
import { subagentNetworkEnvironment } from "./network-environment";
import { registerEidnaraTools } from "./tools";

// Taken as this module loads, before a tool of the subagent can run.
const started = subagentNetworkEnvironment();
const managedDemandStart = createLazyManagedDemandStart({
    declaringModuleUrl: import.meta.url,
    parentPackageName: "@eidnara/pi",
    startedEnvironment: () => started,
});

export default function eidnaraSubagentExtension(pi: ExtensionAPI): void {
    configureManagedDemandStart(managedDemandStart);
    // Shared-core session writes tag rows with `harness='pi'`.
    setHarness("pi");

    pi.on("session_start", async (_event, ctx) => {
        // The child is a process of its own, and its route counts for the project as any other.
        watchAddresses(resolveProjectRootDirectory(process.cwd()), {
            current: () => piAddresses(calledModels(ctx), started),
            listed: () => listedForSession(ctx),
            environment: started,
        });
        try {
            const startRoot = resolveProjectRootDirectory(process.cwd());
            goByInstallation(() => installedManifestDigest(import.meta.url, "@eidnara/pi"));
            const {
                config: cfg,
                person,
                unreadUserFile: unreadAtStart,
                registrationPromptSurface,
                withholdsResults,
            } = loadPiConfig({ cwd: startRoot });
            configurePrincipal(person);

            registerEidnaraTools(pi, {
                kernelClient: createPiKernelClientResolver(
                    // The resolver loads configuration from `projectRoot`; a `/cd` into another project dials with that project's `memory.enabled` and connection file, not the startup ones. Where the start could not read the user's file and so named nobody, its own configuration, with memory off, holds at its root, and memory stays off at each other one while the file names a person.
                    (projectRoot) =>
                        unreadAtStart !== undefined && projectRoot === startRoot
                            ? cfg
                            : loadPiConfig({ cwd: projectRoot, unreadAtStart }).config,
                ),
                rustToolBackends: {},
                resolveProjectIdentity: (ctx) =>
                    resolveProjectIdentityForSession(ctx.cwd, cfg.allow_home_project),
                memoryToolEnabled: false,
                // Hidden child sessions have no parent note ID.
                sessionScopedToolsDisabled: true,
                todowriteEnabled: cfg.todowrite.enabled,
                todowriteCommandEnabled: false,
                promptSurface: registrationPromptSurface,
                withholdsResults: () => withholdsResults,
            });

            log(
                `[pi-subagent] registered tools: eidnara_search${cfg.todowrite.enabled ? ", todowrite" : ""}` +
                    ` (eidnara_note omitted: --no-session child; memory=${cfg.memory.enabled})`,
            );
        } catch (err) {
            const message = err instanceof Error ? err.message : String(err);
            log(`[pi-subagent] startup failed: ${message}`);
            process.exitCode = 1;
            throw err;
        }
    });
}
