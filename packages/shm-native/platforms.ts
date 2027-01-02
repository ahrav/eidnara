// Written by `bun scripts/platform-table.ts` from `platforms.supported` of `release/host-release.json`, which an
// installed package cannot reach. `scripts/platform-table.test.ts` fails where the two differ.
export const PLATFORM_PACKAGES = {
    "linux-x64": {
        package: "@eidnara/host-linux-x64-gnu",
        target: "linux-x64-gnu",
        nativeTarget: "linux-x86_64",
    },
    "linux-arm64": {
        package: "@eidnara/host-linux-arm64-gnu",
        target: "linux-arm64-gnu",
        nativeTarget: "linux-aarch64",
    },
} as const;
