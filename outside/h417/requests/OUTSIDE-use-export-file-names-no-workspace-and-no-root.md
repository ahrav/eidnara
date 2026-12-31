OUTSIDE use: the file of `workspace export` names neither the workspace nor the root it was written from: the exports of two organizations' workspaces of one id are equal but for the memory's text and the digest

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7, the case "identical names across organizations"), host x86_64, the default branch at `0674f79024`, installed by the README's Install block. A small finding, for the ticket that builds the command which reads such a file into another data root (README, "Handing one workspace's memory to another data root": "This build writes the file; the command that reads one into another data root is not in it yet").

**What I did.** Two organizations, a data root each (`$S/a`, `$S/b`), each with a workspace `main` and one note under the name `launch`, as two hosts that chose the same names have them. The operator archives and exports each, as the README says (`runs/exports.txt`):

```
$ XDG_DATA_HOME=$S/a eidnara-host workspace export --workspace main --operator olga --to $S/exports/main-a.export
{"records":1,"revisions":1,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root; data root: $S/a
$ XDG_DATA_HOME=$S/b eidnara-host workspace export --workspace main --operator olga --to $S/exports/main-b.export
{"records":1,…,"state":"written"}
eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root; data root: $S/b
```

**What the two files hold** (`exports/main-a.export`, `exports/main-b.export`, 437 bytes each, mode 0600):

```
{"form":"eidnara-workspace-memory","version":1}
{"object_id":"mem_1f160f0609ccea53706c81535838ca7d","decision_id":"dec_1f160f0609ccea53706c81535838ca7d","revision":1,"lineage":"eidnara_memory","source_kind":"assistant","category":"DECISION","sensitivity":"normal","summary":"acme launches the falcon release in march","rationale":"","state":"live"}
{"lines":1,"sha256":"5b001bd93b1f89ab7da5080e56c8b49f07ab1017cb00c8ba4396e54157325bfd"}
```

and the same three lines with `"summary":"globex launches the heron release in june"` and another digest. Line 1 is equal in both; line 2 is equal but for the summary (the key, the second id and the revision are the same, since the names were); 100 of 437 bytes differ, all of them in the summary and the digest. Lines of either file that hold the workspace's id, the operator, a time, the data root or anything of the store they came from: 0.

**Why it matters.** Behind the command's own line on standard error, which names the root once, nothing ties a file to the organization it belongs to but the name the operator gave it. With equal names in two organizations the two files are two answers to one question, and the command that will read a file into a root has nothing in the file to refuse the wrong one by: not the workspace it was written from, not a mark of the store. The memories' keys are equal too, so a read into the wrong root would meet records of its own under the same keys.

**What the documents say.** README: "It holds no memory of another workspace and nothing that was typed and is no memory, and outside the words of the memories, their keys and second ids, and the kind and the lineage that a writer gave them, it names no person". That it names no workspace and no store is not said, and may be meant (a workspace id can hold a name).

**What I would change.** Give the file's first line what the reading command will need in order to refuse: a digest of the workspace's id, or the id itself where the owner allows it, a mark of the store that wrote it (one that is no path), and the time of the export; and have the reading command name both sides before it writes. If the file is to stay as it is, say so in the README's section, with the advice to name the file for its organization.

**Limits.** One run, one record a workspace, unmapped workspaces. The reading command does not exist yet, so the harm is a forecast.
