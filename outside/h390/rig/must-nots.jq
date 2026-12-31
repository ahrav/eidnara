# Outside seat h390: the cells of route-order-must-nots.test.ts as lines, one for each cell and order.
def cell($name; $c): $c | to_entries[] | "\($name) \(.key): rank \(.value.rank // "-") of \(.value.results) results, \(.value.report), revision \(.value.revision // "-"), label \(.value.label // "-"), read \(.value.read.outcome // "-") \(.value.read.summary // "" | .[0:60])";
"same Find twice: " + (.same_find_twice | to_entries | map("\(.key) one process \(.value.same_in_one_process) two processes \(.value.same_in_two_processes)") | join("; ")),
"version 2: " + (.version_2 | to_entries | map("\(.key) same keys as version 1 \(.value.same_keys), reports \(.value.reports_version_2 | tostring)") | join("; ")),
cell("other workspace, the foreign key in the project's Find"; .other_workspace.in_the_projects_find),
cell("other workspace, the project's own memory"; .other_workspace.the_projects_own_memory),
cell("other workspace, the foreign key in its own Find"; .other_workspace.in_its_own_find),
cell("archived, before"; .archived.before),
cell("archived, at once"; .archived.at_once),
cell("archived, caught up"; .archived.caught_up),
cell("revised, before"; .revised.before),
cell("revised, at once"; .revised.at_once),
cell("revised, caught up"; .revised.caught_up),
cell("memory off"; .memory_off),
cell("memory on again"; .memory_on_again)
