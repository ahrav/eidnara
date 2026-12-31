/**
 * The control of a row of the fault registry (`crates/eval-core/fault-cases.tsv`, its seventh field): true where
 * `EIDNARA_FAULT_CONTROL` names `row`. The test then puts the benign twin of its fault in the fault's place (a daemon
 * that runs throughout for one that is ended, a statement that corrects nothing, a fresh run for a replay) and changes
 * nothing else, so a run under the control has to fail: a test that passes it does not tell its fault from no fault.
 */
export function faultControl(row: string): boolean {
    return process.env.EIDNARA_FAULT_CONTROL === row;
}
