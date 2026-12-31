import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type DaemonReason, remediationForReason } from "../shared/host-lifecycle/contract";
import { HostLifecyclePolicy, type LifecyclePolicyOptions } from "../shared/host-lifecycle/policy";
import { shellQuote } from "../shared/shell-quote";

/** Written by hand, so that no test takes it from the module that says it. */
export const UPDATED_SENTENCE =
    "Eidnara was updated while this session was open. Close this harness and open this session again to have it back: " +
    "no reinstall and no restart of the daemon is needed. What you type here until then is read for memory only once " +
    "you go on in this session again, within 48 hours.";

/** The same in the builds before, whose servers a terminal of this build can ask. */
export const EARLIER_UPDATED_SENTENCE =
    "Eidnara was updated while this session was open. Close this harness and open it again to have it back: " +
    "nothing else is needed, no reinstall and no restart of the daemon.";

/** What stands behind a daemon of another build in a text that a plugin prints into a session. */
export const TYPED_SENTENCE =
    "What you type in this session while this stands is read for memory only once you go on in it again, within 48 hours.";

const MANIFEST = '{"build":"before the update"}';
/** What `sha256sum` gives for `MANIFEST`. The file ends in a newline beside it, which no digest counts. */
const DIGEST = "1269fddb70863ede7b8efa69d81095078f333afd3eeb1ed22ae1ad2ee8df79db";

/** A package directory under `root` whose launcher refuses each start, and the policy of a process that began with it. */
export function refusingInstall(root: string) {
    const packageDir = join(root, "package");
    const manifest = join(packageDir, "payload-manifest.json");
    const answer = join(root, "answer.json");
    const launcher = join(root, "launcher.sh");
    mkdirSync(packageDir);
    writeFileSync(manifest, `${MANIFEST}\n`);
    writeFileSync(launcher, `#!/bin/sh\ncat ${shellQuote(answer)}\nexit 1\n`);
    chmodSync(launcher, 0o700);
    return {
        manifest,
        /** Puts another build in the place of the one that the process loaded, as a package manager does. */
        update: () => writeFileSync(manifest, '{"build":"behind the update"}\n'),
        /** What the launcher answers from here on. */
        refuse: (state: string, reason: DaemonReason) =>
            writeFileSync(
                answer,
                JSON.stringify({
                    schema: "eidnara.daemon/v1",
                    command: "start",
                    ok: false,
                    state,
                    reason,
                    remediation: remediationForReason(reason),
                    effects: null,
                    checks: [],
                    versions: {
                        release: "0.1.0",
                        proof: null,
                        daemon: null,
                        context: null,
                        local_embeddings: null,
                        model_execution: null,
                    },
                }),
            ),
        policy: (options: LifecyclePolicyOptions = {}) =>
            new HostLifecyclePolicy({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: launcher },
                platformReaders: {
                    platform: "linux",
                    arch: "x64",
                    kernelRelease: () => "6.1.0",
                    glibcVersion: () => "2.34",
                    procSelfFdUsable: () => true,
                },
                payloadDir: packageDir,
                payloadManifestDigest: DIGEST,
                ...options,
            }),
    };
}
