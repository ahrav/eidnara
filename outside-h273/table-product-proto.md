### W01 (TwoWorkspaces, Nothing behind the first end): capture of workspace 1 by SessionDelete, then capture of workspace 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 2 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### W02 (TwoWorkspaces, Nothing behind the first end): capture of workspace 2 by SessionDelete, then capture of workspace 1 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 2 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### W03 (TwoWorkspaces, Nothing behind the first end): capture of workspace 1 by Expiry, then capture of workspace 2 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 2 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### W04 (TwoWorkspaces, Nothing behind the first end): capture of workspace 2 by Expiry, then capture of workspace 1 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 2 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 1 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### W05 (TwoWorkspaces, Nothing behind the first end): capture of workspace 1 by SessionDelete, then capture of workspace 2 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 2 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### W06 (TwoWorkspaces, Nothing behind the first end): capture of workspace 1 by Expiry, then capture of workspace 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 2 by SessionDelete at +20.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### W07 (TwoWorkspaces, Nothing behind the first end): capture of workspace 1 by EraseProject, then capture of workspace 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by EraseProject at +0.0 d: available, erase done; repeated: available, erase done | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 2 | capture of workspace 2 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 34 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### W08 (TwoWorkspaces, Restart behind the first end): capture of workspace 1 by SessionDelete, then capture of workspace 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 1r | daemon restarted | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 2 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### W09 (TwoWorkspaces, Rebuild behind the first end): capture of workspace 1 by SessionDelete, then capture of workspace 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1r | projection rebuilt | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 2 | capture of workspace 2 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| r | projection rebuilt | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| rr | each erase repeated under its key: none was made | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 30 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.9 s)

### W10 (TwoWorkspaces, Restart behind the first end): capture of workspace 1 by Expiry, then capture of workspace 2 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 1r | daemon restarted | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 2 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### W11 (TwoWorkspaces, Rebuild behind the first end): capture of workspace 1 by Expiry, then capture of workspace 2 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1 | capture of workspace 1 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1r | projection rebuilt | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 2 | capture of workspace 2 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| r | projection rebuilt | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| rr | each erase repeated under its key: none was made | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of workspace 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 1.2 s)

### S01 (TwoSessions, Nothing behind the first end): capture of session 1 by SessionDelete, then capture of session 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of session 1 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of session 2 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### S02 (TwoSessions, Nothing behind the first end): capture of session 2 by SessionDelete, then capture of session 1 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of session 2 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of session 1 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### S03 (TwoSessions, Nothing behind the first end): capture of session 1 by Expiry, then capture of session 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of session 1 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of session 2 by SessionDelete at +20.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### S04 (TwoSessions, Nothing behind the first end): capture of session 2 by SessionDelete, then capture of session 1 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of session 2 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of session 1 by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +20.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### S05 (TwoSessions, Restart behind the first end): capture of session 1 by SessionDelete, then capture of session 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of session 1 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 1r | daemon restarted | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of session 2 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### S06 (TwoSessions, Rebuild behind the first end): capture of session 1 by SessionDelete, then capture of session 2 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of session 1: evidence read: yes; descriptor live<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1 | capture of session 1 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1r | projection rebuilt | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 2 | capture of session 2 by SessionDelete at +0.0 d: ok | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| r | projection rebuilt | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| rr | each erase repeated under its key: none was made | capture of session 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>capture of session 2: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 30 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.9 s)

### T01 (TypedAndPasted, Nothing behind the first end): typed message by Expiry, then stored body by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | typed message: evidence read: yes; descriptor live<br>stored body: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | typed message by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | typed message: evidence read: no (ReferenceUnavailable); descriptor retired<br>stored body: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | stored body by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | typed message: evidence read: no (ReferenceUnavailable); descriptor retired<br>stored body: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### T02 (TypedAndPasted, Nothing behind the first end): stored body by Expiry, then typed message by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | typed message: evidence read: yes; descriptor live<br>stored body: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | stored body by Expiry at +20.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | typed message: evidence read: yes; descriptor live<br>stored body: evidence read: no (ReferenceUnavailable); descriptor retired | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | typed message by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | typed message: evidence read: no (ReferenceUnavailable); descriptor retired<br>stored body: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### T03 (TypedAndPasted, Nothing behind the first end): typed message by SessionDelete, then stored body by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | typed message: evidence read: yes; descriptor live<br>stored body: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | typed message by SessionDelete at +0.0 d: ok | typed message: evidence read: no (ReferenceUnavailable); descriptor retired<br>stored body: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| 2 | stored body by SessionDelete at +0.0 d: ok | typed message: evidence read: no (ReferenceUnavailable); descriptor retired<br>stored body: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### C01 (TwoCiters, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseRecord, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.4 s)

### C02 (TwoCiters, Nothing behind the first end): citing memory 1 by EraseRecord, then citing memory 2 by EraseRecord, then cited capture by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: no (ReferenceUnavailable); descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable)<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable) | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### C03 (TwoCiters, Nothing behind the first end): citing memory 1 by EraseRecord, then cited capture by SessionDelete, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### C04 (TwoCiters, Nothing behind the first end): cited capture by Expiry, then citing memory 1 by EraseRecord, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by Expiry at +30.0 d: the daemon's own pass: sweep retired 0 kept 1, healthy true | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseRecord at +30.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | citing memory 2 by EraseRecord at +30.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.4 s)

### C05 (TwoCiters, Nothing behind the first end): citing memory 1 by EraseRecord, then citing memory 2 by EraseRecord, then cited capture by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | cited capture by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | cited capture: evidence read: no (ReferenceUnavailable); descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable)<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable) | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.4 s)

### C06 (TwoCiters, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by Correct, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by Correct at +0.0 d: available | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 3 live evidence rows that nothing owns or cites, 381 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.4 s)

### C07 (TwoCiters, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by Mark, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by Mark at +0.0 d: available, denied false | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.5 s)

### C08 (TwoCiters, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseProject

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### C09 (TwoCiters, Restart behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseRecord, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1r | daemon restarted | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 3 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.4 s)

### C10 (TwoCiters, Rebuild behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseRecord, then citing memory 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1r | projection rebuilt | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: no cell holds the text |
| 2 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: no cell holds the text |
| 3 | citing memory 2 by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended); families: no cell holds the text |
| r | projection rebuilt | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended); families: no cell holds the text |
| rr | each erase repeated under its key: available, erase done; available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes<br>citing memory 2: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 1.0 s)

### K01 (CaptureAndCiter, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K02 (CaptureAndCiter, Nothing behind the first end): citing memory 1 by EraseRecord, then cited capture by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: no (ReferenceUnavailable); descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable) | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K03 (CaptureAndCiter, Nothing behind the first end): cited capture by Expiry, then citing memory 1 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by Expiry at +30.0 d: the daemon's own pass: sweep retired 0 kept 1, healthy true | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseRecord at +30.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K04 (CaptureAndCiter, Nothing behind the first end): citing memory 1 by EraseRecord, then cited capture by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | cited capture by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | cited capture: evidence read: no (ReferenceUnavailable); descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable) | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K05 (CaptureAndCiter, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by Correct

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by Correct at +0.0 d: available | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 3 live evidence rows that nothing owns or cites, 381 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K06 (CaptureAndCiter, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by Mark

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by Mark at +0.0 d: available, denied false | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.4 s)

### K07 (CaptureAndCiter, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseProject

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N01 (NoteAndRule, Nothing behind the first end): note by EraseRecord, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N02 (NoteAndRule, Nothing behind the first end): rule by EraseRecord, then note by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 2 ended) |
| 2 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### N03 (NoteAndRule, Nothing behind the first end): note by Correct, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by Correct at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 1 live but unowned, 0 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N04 (NoteAndRule, Nothing behind the first end): note by Mark, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by Mark at +0.0 d: available, denied false | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 2 ended) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N05 (NoteAndRule, Nothing behind the first end): note by EraseRecord, then rule by Correct

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended) |
| 2 | rule by Correct at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 2 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 2 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 2 live evidence rows that nothing owns or cites, 214 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N06 (NoteAndRule, Nothing behind the first end): note by EraseProject

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### N07 (NoteAndRule, Restart behind the first end): note by EraseRecord, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended) |
| 1r | daemon restarted | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N08 (NoteAndRule, Rebuild behind the first end): note by EraseRecord, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended); families: lexical: 3, lexical_content: 3, payloads: 1 |
| 1 | note by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended); families: lexical: 3, lexical_content: 3, payloads: 1 |
| 1r | projection rebuilt | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 3 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| r | projection rebuilt | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 3 ended); families: no cell holds the text |
| rr | each erase repeated under its key: available, erase done; available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended); families: no cell holds the text |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.9 s)

### M01 (TwoMemories, Nothing behind the first end): memory of workspace 1 by EraseRecord, then memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### M02 (TwoMemories, Nothing behind the first end): memory of workspace 2 by EraseRecord, then memory of workspace 1 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | memory of workspace 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### M03 (TwoMemories, Nothing behind the first end): memory of workspace 1 by EraseProject, then memory of workspace 2 by EraseProject

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 1 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | memory of workspace 2 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### M04 (TwoMemories, Nothing behind the first end): memory of workspace 1 by Correct, then memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 1 by Correct at +0.0 d: available | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 1 live but unowned, 0 ended) |
| 2 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### M05 (TwoMemories, Restart behind the first end): memory of workspace 1 by EraseProject, then memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 1 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 1r | daemon restarted | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### X01 (CaptureAndMemory, Nothing behind the first end): capture of workspace 1 by SessionDelete, then memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### X02 (CaptureAndMemory, Nothing behind the first end): memory of workspace 2 by EraseRecord, then capture of workspace 1 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### X03 (CaptureAndMemory, Nothing behind the first end): capture of workspace 1 by Expiry, then memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | capture of workspace 1 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | memory of workspace 2 by EraseRecord at +30.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### X04 (CaptureAndMemory, Nothing behind the first end): memory of workspace 2 by EraseRecord, then capture of workspace 1 by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | capture of workspace 1 by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### X05 (CaptureAndMemory, Nothing behind the first end): memory of workspace 2 by Correct, then capture of workspace 1 by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 2 by Correct at +0.0 d: available | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 1 live but unowned, 0 ended) |
| 2 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### X06 (CaptureAndMemory, Nothing behind the first end): memory of workspace 2 by Correct, then capture of workspace 1 by SessionDelete, then memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 2 by Correct at +0.0 d: available | capture of workspace 1: evidence read: yes; descriptor live<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 1 live but unowned, 0 ended) |
| 2 | capture of workspace 1 by SessionDelete at +0.0 d: ok | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 1 ended) |
| 3 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | capture of workspace 1: evidence read: no (ReferenceUnavailable); descriptor retired<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N09 (NoteAndRule, Nothing behind the first end): note by Correct, then rule by EraseRecord, then note by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by Correct at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 1 live but unowned, 0 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 2 ended) |
| 3 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N10 (NoteAndRule, Nothing behind the first end): note by Retire, then rule by Retire

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by Retire at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 1 live but unowned, 0 ended) |
| 2 | rule by Retire at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 2 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 3 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 3 live evidence rows that nothing owns or cites, 321 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### N11 (NoteAndRule, Nothing behind the first end): note by Retire, then rule by Retire, then note by EraseRecord, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by Retire at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 1 live but unowned, 0 ended) |
| 2 | rule by Retire at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 2 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 3 live but unowned, 0 ended) |
| 3 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 2 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 2 live but unowned, 1 ended) |
| 4 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### M06 (TwoMemories, Nothing behind the first end): memory of workspace 1 by Correct, then memory of workspace 2 by EraseRecord, then memory of workspace 1 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory of workspace 1: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | memory of workspace 1 by Correct at +0.0 d: available | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 1 live but unowned, 0 ended) |
| 2 | memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 1 ended) |
| 3 | memory of workspace 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory of workspace 1: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>memory of workspace 2: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### N12 (NoteAndRuleTogether, Nothing behind the first end): note by EraseRecord, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 1 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### N13 (NoteAndRuleTogether, Nothing behind the first end): rule by EraseRecord, then note by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 2 ended) |
| 2 | note by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 3 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### N14 (NoteAndRuleTogether, Nothing behind the first end): note by Correct, then rule by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | note: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (3 held, 0 live but unowned, 0 ended) |
| 1 | note by Correct at +0.0 d: available | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 2 of 2 live, 2 read by evidence | stands | consistent: file stands under a holder (2 held, 1 live but unowned, 0 ended) |
| 2 | rule by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | note: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence<br>rule: by id: no row; list: no row; block read: no row; claims: 0 of 2 live, 0 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 2 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### O01 (OneCapture, Nothing behind the first end): capture by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | capture by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### O02 (OneCapture, Nothing behind the first end): capture by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | capture by SessionDelete at +0.0 d: ok | capture: evidence read: no (ReferenceUnavailable); descriptor retired | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### O03 (OneCapture, Rebuild behind the first end): capture by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1 | capture by SessionDelete at +0.0 d: ok | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 1 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1r | projection rebuilt | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 1 ended); families: no cell holds the text |
| r | projection rebuilt | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 1 ended); families: no cell holds the text |
| rr | each erase repeated under its key: none was made | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 1 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 30 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.8 s)

### O04 (OneCapture, Rebuild behind the first end): capture by Expiry

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | capture: evidence read: yes; descriptor live | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1 | capture by Expiry at +30.0 d: the daemon's own pass: sweep retired 1 kept 0, healthy true | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1r | projection rebuilt | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended); families: no cell holds the text |
| r | projection rebuilt | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended); families: no cell holds the text |
| rr | each erase repeated under its key: none was made | capture: evidence read: no (ReferenceUnavailable); descriptor retired | stands | LEFT: file stands, no holder and no live row; last row ended at +30.0 d (0 held, 0 live but unowned, 1 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 1.0 s)

### O05 (OneMemory, Nothing behind the first end): memory by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | memory by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | memory: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 0 read by evidence | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### O06 (OneMemory, Nothing behind the first end): memory by Correct

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | memory by Correct at +0.0 d: available | memory: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### O07 (OneMemory, Nothing behind the first end): memory by Retire

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | memory by Retire at +0.0 d: available | memory: by id: no row; list: no row; block read: no row; claims: 0 of 1 live, 1 read by evidence | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline no deadline (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### O08 (OneMemory, Nothing behind the first end): memory by Mark

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | memory: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | memory by Mark at +0.0 d: available, denied false | memory: by id: text (source eidnara_memory, revision 1); list: text (source eidnara_memory, revision 1); block read: no row; claims: 1 of 1 live, 1 read by evidence | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### B01 (TwoStated, Nothing behind the first end): stated memory of workspace 1 by EraseRecord, then stated memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | stated memory of workspace 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: no row; list: no row; block read: no row; search by words: no row<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | stated memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: no row; list: no row; block read: no row; search by words: no row<br>stated memory of workspace 2: by id: no row; list: no row; block read: no row; search by words: no row | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.2 s)

### B02 (TwoStated, Nothing behind the first end): stated memory of workspace 2 by EraseProject, then stated memory of workspace 1 by EraseProject

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | stated memory of workspace 2 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: no row; list: no row; block read: no row; search by words: no row | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | stated memory of workspace 1 by EraseProject at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: no row; list: no row; block read: no row; search by words: no row<br>stated memory of workspace 2: by id: no row; list: no row; block read: no row; search by words: no row | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### B03 (TwoStated, Nothing behind the first end): stated memory of workspace 1 by Mark, then stated memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | stated memory of workspace 1 by Mark at +0.0 d: available, denied false | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: no row; search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 2 | stated memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: no row; search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: no row; list: no row; block read: no row; search by words: no row | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### B04 (TwoStated, Restart behind the first end): stated memory of workspace 1 by EraseRecord, then stated memory of workspace 2 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | stated memory of workspace 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: no row; list: no row; block read: no row; search by words: no row<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 1r | daemon restarted | stated memory of workspace 1: by id: no row; list: no row; block read: no row; search by words: no row<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | stated memory of workspace 2 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | stated memory of workspace 1: by id: no row; list: no row; block read: no row; search by words: no row<br>stated memory of workspace 2: by id: no row; list: no row; block read: no row; search by words: no row | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### B05 (TwoStated, Nothing behind the first end): stated memory of workspace 1 by Correct, then stated memory of workspace 2 by Retire

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | stated memory of workspace 1 by Correct at +0.0 d: invalid:admission_policy | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 2 | stated memory of workspace 2 by Retire at +0.0 d: invalid:admission_policy | stated memory of workspace 1: by id: text (source ours-a-lineage, revision 1); list: text (source ours-a-lineage, revision 1); block read: text (source ours-a-lineage, revision 1); search by words: text (source ours-a-lineage, revision 1)<br>stated memory of workspace 2: by id: text (source theirs-b-lineage, revision 1); list: text (source theirs-b-lineage, revision 1); block read: text (source theirs-b-lineage, revision 1); search by words: text (source theirs-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### B06 (TwoStatedTogether, Nothing behind the first end): first stated memory by EraseRecord, then second stated memory by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | first stated memory: by id: text (source first-a-lineage, revision 1); list: text (source first-a-lineage, revision 1); block read: text (source first-a-lineage, revision 1); search by words: text (source first-a-lineage, revision 1)<br>second stated memory: by id: text (source second-b-lineage, revision 1); list: text (source second-b-lineage, revision 1); block read: text (source second-b-lineage, revision 1); search by words: text (source second-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended) |
| 1 | first stated memory by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | first stated memory: by id: no row; list: no row; block read: no row; search by words: no row<br>second stated memory: by id: text (source second-b-lineage, revision 1); list: text (source second-b-lineage, revision 1); block read: text (source second-b-lineage, revision 1); search by words: text (source second-b-lineage, revision 1) | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended) |
| 2 | second stated memory by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | first stated memory: by id: no row; list: no row; block read: no row; search by words: no row<br>second stated memory: by id: no row; list: no row; block read: no row; search by words: no row | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### B07 (TwoStatedTogether, Rebuild behind the first end): second stated memory by EraseRecord, then first stated memory by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | first stated memory: by id: text (source first-a-lineage, revision 1); list: text (source first-a-lineage, revision 1); block read: text (source first-a-lineage, revision 1); search by words: text (source first-a-lineage, revision 1)<br>second stated memory: by id: text (source second-b-lineage, revision 1); list: text (source second-b-lineage, revision 1); block read: text (source second-b-lineage, revision 1); search by words: text (source second-b-lineage, revision 1) | stands | consistent: file stands under a holder (2 held, 0 live but unowned, 0 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1 | second stated memory by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | first stated memory: by id: text (source first-a-lineage, revision 1); list: text (source first-a-lineage, revision 1); block read: text (source first-a-lineage, revision 1); search by words: text (source first-a-lineage, revision 1)<br>second stated memory: by id: no row; list: no row; block read: no row; search by words: no row | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 2, lexical_content: 2, payloads: 1 |
| 1r | projection rebuilt | first stated memory: by id: text (source first-a-lineage, revision 1); list: text (source first-a-lineage, revision 1); block read: text (source first-a-lineage, revision 1); search by words: text (source first-a-lineage, revision 1)<br>second stated memory: by id: no row; list: no row; block read: no row; search by words: no row | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 1 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 2 | first stated memory by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | first stated memory: by id: no row; list: no row; block read: no row; search by words: no row<br>second stated memory: by id: no row; list: no row; block read: no row; search by words: no row | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| r | projection rebuilt | first stated memory: by id: no row; list: no row; block read: no row; search by words: no row<br>second stated memory: by id: no row; list: no row; block read: no row; search by words: no row | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| rr | each erase repeated under its key: available, erase done; available, erase done | first stated memory: by id: no row; list: no row; block read: no row; search by words: no row<br>second stated memory: by id: no row; list: no row; block read: no row; search by words: no row | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 2 ended); families: no cell holds the text |
| last | when the file leaves | gone with the end itself | | behind the last end: 0 live evidence rows that nothing owns or cites, 0 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.9 s)

### K08 (CaptureAndCiter, Nothing behind the first end): cited capture by SessionDelete, then citing memory 1 by Retire

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by Retire at +0.0 d: available | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 3 live evidence rows that nothing owns or cites, 381 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K09 (CaptureAndCiter, Nothing behind the first end): citing memory 1 by Retire, then cited capture by SessionDelete

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | citing memory 1 by Retire at +0.0 d: available | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: no (ReferenceUnavailable); descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: no (ReferenceUnavailable) | gone | consistent: file gone, no holder (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone with the end itself | | behind the last end: 2 live evidence rows that nothing owns or cites, 274 bytes; a hundred days on: 2 live evidence rows that nothing owns or cites, 274 bytes |

(ran in 0.2 s)

### K10 (CaptureAndCiter, Restart behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 1r | daemon restarted | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| 2 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (claim_artifacts); repeated: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended) |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.3 s)

### K11 (CaptureAndCiter, Rebuild behind the first end): cited capture by SessionDelete, then citing memory 1 by EraseRecord

| step | ended, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 0 | planted | cited capture: evidence read: yes; descriptor live<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1 | cited capture by SessionDelete at +0.0 d: ok | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: lexical: 1, lexical_content: 1, payloads: 1 |
| 1r | projection rebuilt | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended); families: no cell holds the text |
| 2 | citing memory 1 by EraseRecord at +0.0 d: available, erase pending (search_projection); repeated: available, erase pending (search_projection) | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended); families: no cell holds the text |
| r | projection rebuilt | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended); families: no cell holds the text |
| rr | each erase repeated under its key: available, erase done | cited capture: evidence read: yes; descriptor retired<br>citing memory 1: memory by id: no row; live citations: 0; cited evidence read: yes | stands | LEFT: file stands, no holder; live rows that nothing owns or cites keep it, deadline +30.0 d (0 held, 1 live but unowned, 0 ended); families: no cell holds the text |
| last | when the file leaves | gone at the maintenance 0 d behind the last end (the daemon's own pass: sweep retired 0 kept 0, healthy true) | | behind the last end: 1 live evidence rows that nothing owns or cites, 107 bytes; a hundred days on: 0 live evidence rows that nothing owns or cites, 0 bytes |

(ran in 0.9 s)

