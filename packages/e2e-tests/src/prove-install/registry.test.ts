import { expect, it } from "bun:test";
import { packageIn } from "./registry";

// The forms in which npm 11 asks for a package's description, for its archive, and for the audit.
it.each([
    ["/@eidnara%2fhost-linux-arm64-gnu", "@eidnara/host-linux-arm64-gnu"],
    ["/@eidnara/cli/-/cli-0.1.0.tgz", "@eidnara/cli"],
    ["/jsonc-parser", "jsonc-parser"],
    ["/jsonc-parser/-/jsonc-parser-3.3.1.tgz?x=1", "jsonc-parser"],
    ["/-/npm/v1/security/advisories/bulk", undefined],
])("reads %s as %s", (path, name) => {
    expect(packageIn(path)).toBe(name);
});
