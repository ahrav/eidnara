import { type RefusedConfigError, shownPlainText } from "../config/schema/eidnara";

export function openCodeConfigRefusalNotice(error: RefusedConfigError): string {
    return `Eidnara is off: ${error.message} Restart OpenCode after fixing the file.`;
}

export function openCodeConfigFileNotice(error: RefusedConfigError): string {
    const refusal = `${error.message} The next OpenCode start leaves Eidnara off while the file holds it; restart OpenCode after fixing the file.`;
    const line = error.unreadTransientTools;
    return line ? `${refusal}\n\n${shownPlainText(line, Number.POSITIVE_INFINITY)}` : refusal;
}
