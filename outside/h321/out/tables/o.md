| place | `status` before | the start says | list: project | typed rule taken | search | fold at turn | list: project | `status` | list: neighbour |
|---|---|---|---|---|---|---|---|---|---|
| none | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |
| datahome | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |
| datahome775 | data_dir_insecure | N3 | X1 | 0 | X1 | -1 | X1 | data_dir_insecure | X1 |
| eidnara | wedged | N3 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| context | stopped | N1 | X4 | 0 | X2 | -1 | X2 | storage_unavailable | X2 |
| kernel | stopped | N1 | X3 | 0 | X3 | 1 | X3 | kernel_starting | X3 |
| artifacts | stopped | N1 | X3 | 0 | X3 | 1 | X3 | kernel_starting | X3 |
| run | wedged | N3 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| coordination | wedged | N3 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| tmp | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |
| project | stopped | N1 | none | 0 | found 0 | 1 | none | running | 3 m |
| home | stopped | N1 | none | 0 | found 0 | 1 | none | running | none |
| install | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |

| place | archive: `cp -a` of `context` | deletion: `delete-memory` | then project / neighbour | restore, then project / neighbour | update: npm | then rule taken, project / neighbour | `status` at the end | `stop`, then `status` |
|---|---|---|---|---|---|---|---|---|
| none | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| datahome | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, (rig: no answer) / 3 m | running | stopping (stopping) |
| datahome775 | 34 files | refused: insecure managed directory component | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | data_dir_insecure | data_dir_insecure |
| eidnara | 34 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| context | a link alone, 0 files | unknown: store_starting | X2 / X2 | X2 / X2 | 0 | 0, X2 / X2 | storage_unavailable | stopped |
| kernel | 4 files, 1 link in the place of a directory | unknown: store_starting | X3 / X3 | X3 / X3 | 0 | 0, X3 / X3 | kernel_starting | stopped |
| artifacts | 8 files, 1 link in the place of a directory | unknown: store_starting | X3 / X3 | X3 / X3 | 0 | 0, X3 / X3 | kernel_starting | stopped |
| run | 34 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| coordination | 34 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| tmp | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| project | 35 files | done | none / 3 m | none / 3 m | 0 | 1, 1 m / 3 m | running | stopped |
| home | 36 files | done | none / none | none / none | 0 | 1, 1 m / none | running | stopped |
| install | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
