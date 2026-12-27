import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { RECOMP_DESCRIPTION, RECOMP_OFF } from "@eidnara/opencode/shared/recomp-command";
import { sendCommandAnswer } from "./pi-command-utils";

export function registerCtxRecompCommand(pi: ExtensionAPI): void {
    pi.registerCommand("eidnara-recomp", {
        description: RECOMP_DESCRIPTION,
        handler: async (_args, ctx) =>
            sendCommandAnswer(pi, ctx, {
                title: "/eidnara-recomp",
                text: `## Eidnara Recomp: Off\n\n${RECOMP_OFF}`,
                level: "warning",
            }),
    });
}
