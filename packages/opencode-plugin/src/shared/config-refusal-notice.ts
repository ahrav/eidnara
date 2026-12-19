import type { UnknownConfigKeyError } from "../config/schema/eidnara";

export function openCodeConfigRefusalNotice(error: UnknownConfigKeyError): string {
    return `Eidnara is off: ${error.message} Restart OpenCode after fixing the file.`;
}
