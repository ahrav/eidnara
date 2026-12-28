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
     * Answers at call time whether the session's directory has a project: a path where it has one.
     * OpenCode's top-level `ctx.directory` reflects the launch directory, not the session's working directory.
     */
    resolveProjectPath: (directory: string) => string | undefined;
    /** Pins the same route root used by every daemon call for one session. */
    resolveSessionDirectory?: SessionDirectoryResolver;
    /** Searches the summaries of the session. Absent where Eidnara folds none, so that source finds nothing there. */
    summaries?: SummarySearch;
}
