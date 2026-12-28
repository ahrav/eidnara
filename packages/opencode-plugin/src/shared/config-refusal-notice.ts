import type { RefusedConfigError } from "../config/schema/eidnara";

export function openCodeConfigRefusalNotice(error: RefusedConfigError): string {
    return `Eidnara is off: ${error.message} Restart OpenCode after fixing the file.`;
}

export function openCodeConfigFileNotice(error: RefusedConfigError): string {
    return `${error.message} The next OpenCode start leaves Eidnara off while the file holds it; restart OpenCode after fixing the file.`;
}
