export type HarnessKind = "opencode" | "pi";

export interface HarnessAdapter {
    readonly kind: HarnessKind;
    readonly displayName: string;
    readonly pluginPackageName: string;

    isInstalled(): boolean;
}
