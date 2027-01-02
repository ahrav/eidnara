import hostRelease from "../../../../release/host-release.json";
import { defaultPlatformReaders, type PlatformReaders } from "../shared/host-lifecycle/bootstrap";

/** What a user reads on the machine of {@link asUnsupportedMachine}. */
export const UNSUPPORTED_MACHINE =
    "Eidnara does not support this machine (linux riscv64, glibc 2.39), so memory, search and folding are off here. " +
    "OpenCode and Pi work as they do without Eidnara.";

/** Has this process take its machine for the one of `readers`, until the function that it gives is called. */
function asMachine(readers: Partial<PlatformReaders>): () => void {
    const own = { ...defaultPlatformReaders };
    Object.assign(defaultPlatformReaders, readers);
    return () => void Object.assign(defaultPlatformReaders, own);
}

/** For one that no release of Eidnara supports. */
export const asUnsupportedMachine = (): (() => void) =>
    asMachine({ platform: "linux", arch: "riscv64", glibcVersion: () => "2.39" });

/** For one at the floors of the first supported platform, whatever machine the test runs on. */
export function asSupportedMachine(): () => void {
    const [row] = hostRelease.platforms.supported;
    if (row === undefined) throw new Error("no platform is supported");
    return asMachine({
        platform: row.os as NodeJS.Platform,
        arch: row.cpu,
        kernelRelease: () => row.kernel_min,
        glibcVersion: () => row.glibc_min,
        procSelfFdUsable: () => true,
    });
}
