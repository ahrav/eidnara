import type { SessionDirectoryResolver } from "../../hooks/context/session-directory";
import type { KernelClientResolver } from "../eidnara-memory/types";
import type { ImitatedReducedArgs } from "../unwrap-imitated-reduced-args";
import type { SEARCH_SOURCES } from "./constants";
import type { SummarySearch } from "./session-summaries";

export type EidnaraSearchSource = (typeof SEARCH_SOURCES)[number];

export interface EidnaraSearchArgs extends ImitatedReducedArgs {
    query?: string;
    /** Of all results. The memories come first. */
    limit?: number;
    /** Restrict search to specific sources. Omit to search all; [] searches none. */
    sources?: EidnaraSearchSource[];
}

export interface EidnaraSearchToolDeps {
    kernelClient: KernelClientResolver;
    /**
     * Resolve the project identity for the session's directory at call time.
     * OpenCode's top-level `ctx.directory` reflects the launch directory, not the session's working directory.
     */
    resolveProjectPath: (directory: string) => string | undefined;
    /** Pins the same route root used by every daemon call for one session. */
    resolveSessionDirectory?: SessionDirectoryResolver;
    /** Searches the summaries of the session. Absent where Eidnara folds none, so that source finds nothing there. */
    summaries?: SummarySearch;
    /** Whether the caller is offered `eidnara_memory`, whose `get` a cut text names. The context researcher is not, nor a Pi session whose tool lists take it out of the registry; one that only switches it off still is. True where it is left out. */
    hasGet?: () => boolean;
}
