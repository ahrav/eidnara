import { RefusedConfigError } from "@eidnara/opencode/config/schema/eidnara";
import { configureUnreadList } from "@eidnara/opencode/hooks/context/module-transport";
import { otherFile } from "@eidnara/opencode/shared/fold-authority-status";
import { type LoadPiConfigOptions, type LoadPiConfigResult, loadPiConfig } from "./index";

/** {@link loadPiConfig} for a process that has routes: where it finds that the user's list of transient tools cannot be read, also in a file that it refuses, the transport holds to that from then on. */
export function loadHeldPiConfig(options: LoadPiConfigOptions): LoadPiConfigResult {
    try {
        const loaded = loadPiConfig(options);
        configureUnreadList(loaded.unreadTransientTools?.shown, otherFile());
        return loaded;
    } catch (error) {
        if (error instanceof RefusedConfigError)
            configureUnreadList(error.unreadTransientTools, otherFile());
        throw error;
    }
}
