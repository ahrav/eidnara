import type { UnknownConfigKeyError } from "../config/schema/eidnara";

export function openCodeConfigRefusalNotice(error: UnknownConfigKeyError): string {
    return `Eidnara is off: ${error.message} Restart OpenCode after fixing the file.`;
}

export function openCodeConfigFileNotice(error: UnknownConfigKeyError): string {
    return `${error.message} The next OpenCode start leaves Eidnara off while the file holds it; restart OpenCode after fixing the file.`;
}
