export function formatConfigWarning(warnings: readonly string[]): string {
    return [
        "## ⚠️ Eidnara Config Warning",
        "",
        "Some configuration values are invalid and were replaced with defaults:",
        "",
        ...warnings.map((warning) => `- ${warning}`),
        "",
        "Check your `eidnara.jsonc` to fix these values.",
    ].join("\n");
}
