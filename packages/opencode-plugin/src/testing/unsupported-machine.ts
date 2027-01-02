import { defaultPlatformReaders } from "../shared/host-lifecycle/bootstrap";

/** What a user reads on the machine of {@link asUnsupportedMachine}. */
export const UNSUPPORTED_MACHINE =
    "Eidnara does not support this machine (linux riscv64, glibc 2.39), so memory, search and folding are off here. " +
    "OpenCode and Pi work as they do without Eidnara.";

/** Has this process take its machine for one that no release of Eidnara supports, until the function that it gives is called. */
export function asUnsupportedMachine(): () => void {
    const own = { ...defaultPlatformReaders };
    Object.assign(defaultPlatformReaders, {
        platform: "linux",
        arch: "riscv64",
        glibcVersion: () => "2.39",
    });
    return () => void Object.assign(defaultPlatformReaders, own);
}
