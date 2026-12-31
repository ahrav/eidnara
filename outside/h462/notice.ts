// Prints the notice that the plugin's own functions give for the configuration files of the home it runs in.
import { detectConflicts, formatConflictShort } from "/data/tsw/tmp/h462.zUcEEk/tip/packages/opencode-plugin/src/shared/conflict-detector";
console.log(formatConflictShort(detectConflicts(process.cwd(), { compactionEnabled: true })));
