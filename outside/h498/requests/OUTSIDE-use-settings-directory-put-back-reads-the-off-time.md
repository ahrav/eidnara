OUTSIDE use: a settings directory put back in place of another turns Eidnara on again and has the sentence typed while off read into memory; the README names three cases in which that can happen, the code's comment five

## What I need

Nothing. This is an outside seat's finding for the lead. It is a small one: a table of the ways of turning on again, one way that the documents do not name, and one line of code that would cover it.

## What I have

Seat h498 (use, usability; O4.5). Build: `origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, installed by the README's Install block on x86_64, Pi 1.10.0 over a scripted model on this host, person `p2`. Records: `~/research/outside/h498/rec/p2.transcript` (labels `w3-mv`, `w4-link`, `w5-dir`, `w6-project`), `rec/p1.transcript` (the edit), `rig/round.sh`, and the same on the branch `eid-outside/eid-1/outside-h498-usability` under `outside/h498/`.

**The sentence.** README, "Turning Eidnara off", step 2: "What you type while it is off is not read into memory when you turn Eidnara on again; what was stored before stays, and is served again then. Turn it on by changing the file, not by removing it: the capture settings name that and two more cases in which it can be read."

**Each round**: Eidnara off by the way named, `eidnara doctor --harness pi` read (`Eidnara is disabled (enabled: false …`), one marked sentence typed in a new Pi session, Eidnara on again by the way named, that session opened again and one more message typed; then the capture request that the model was sent and `/eidnara-memory-mark list <the mark>`.

| Way of turning off and on again | Sentence typed while off | Offered to the model behind the return | Memories of it |
|---|---|---|---|
| the line written into the file and taken out again with an editor's write (`p1`, `turn-on-by-edit`) | 3 (`qvx31zed`, `qvx41zed`, `qvx42zed`) | 0 | 0 |
| a copy kept beside the file (`cp`), the file edited, the copy moved back over it with `mv` (`w3-mv`; the file then has its old modification time, 03:33:37, and a new change time, 03:33:41) | 1 (`qvx71zed`) | 0 | 0 |
| the file is a symbolic link, as the README allows, pointed at an "off" file and back at the "on" file with `ln -sfn` (`w4-link`) | 1 (`qvx72zed`) | 0 | 0 |
| two settings directories, `~/.config/eidnara` and a second one that holds the off file, exchanged by name with `mv` and exchanged back (`w5-dir`) | 1 (`qvx73zed`) | 1 | 1 |
| the project's own `.eidnara/eidnara.jsonc` with `"memory": { "auto_capture": false }`, then without the line (`w6-project`) | 1 (`qvx74zed`) | 1 | 1 |

The last row is what the README says of a project's file ("What is said under it can be read later once the line is out and a session of that time goes on, in Pi once the session is opened again"), so it contradicts nothing; it is in the table because the statement is not met there either.

The fourth row, word for word (`pi:w5-dir-on`, `model-saw:w5-dir-on`): the capture request offered `["user:Hello.","assistant:Noted.","user:qvx73zed","assistant:Noted.","user:Hello again.","assistant:Noted."]`, and the list said `1 of 2 memories of …/p2/work/shop with "qvx73zed".` Pi told nothing at that opening (`told at the reopening: []`). The file behind the return: `mtime=2027-01-01 03:34:05.821258688 +0000 ctime=2027-01-01 03:34:05.821258688 +0000`; the sentence was typed at 03:34:29.

**Which sentence the run contradicts.** The one above, for a person who changes the file's directory and not the file; and its pointer: "the capture settings name that and two more cases". The capture settings (README, Configuration) name the removed file, the clock set back, and a message whose harness gives no time. The code's own comment names more. `crates/daemon/src/memory_capture/switch.rs`, lines 20 to 22: "Neither can it see that a directory, a disk or a link that another link leads through was put in the place of another, where the file in it is newer than the last no." `crates/daemon/src/config.rs`, the comment of `last_change` (lines 1957 to 1963): "What shows nothing: a file that is gone, a directory or a disk that takes the place of another, and a link that another link leads through."

**How a person gets there.** Two profiles of settings kept as two directories; a `~/.config/eidnara` that is reached through a second link that a tool switches (`~/.config/eidnara` to `~/dotfiles/active/eidnara`, `active` to one of two profiles); a home directory put back from a snapshot by renaming directories. It is rarer than an edit, and the other three ways of this table hold.

**What I would change.**

1. One line of code covers the rename: on this host (xfs) a directory that is renamed gets a new change time, and the file in it keeps its own (`dir before: 04:03:51.901 … dir after rename: 04:03:53.111 … file after rename of its directory: 04:03:51.901`). So `last_change` can take the later of the file's stamp and of the stamp of the directory that holds the two names of the user's file. That directory holds nothing else that the product writes; the directories above it change often and stay out. The cost: a file that an editor or a person writes into that directory without changing the settings (a swap file, a kept copy) would then count as a change too, and what was typed before it and not taken in by then would be passed over, as behind any change of the file today.
2. The README's pointer in step 2 then reads true with one more case named where the capture settings list them: a directory or a disk put in the place of another, and a link that another link leads through.

Counts: ways tried at the user's file: 4. Ways on which a sentence typed while off became a memory: 1 (1 of 1 sentence). On the three others: 0 of 5 sentences.
