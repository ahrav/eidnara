OUTSIDE use: both-sides table, part 6 of 6: the neighbours at 32 looks: rows and answers equal around every act typed right

## What I need

Nothing. This is an outside seat's result table for the lead, in six parts; the findings are requests of their own. Part 1 says how to read a record and what the short names stand for.

## What I have

Seat h482 (use, usability), the build as in part 1. A look (`rig/look.sh`) reads every workspace of a giving and a receiving root. Its first line is the census: `workspace show` of each, as `<root>:<workspace>=<memories>/<kept for one person><o for open, a for archived>`. Its second line holds, for each neighbour, the SHA-256 (12 hex) and the count of its rows in the two stores (every row that holds its scope id or one of its memories' ids, from a dump of every table, but for `kernel.outbox`) and the SHA-256 of what a gateway bound to it answers to one Find and the Reads of its results. Where that line is equal to the one of the look before, it reads `= neighbours: rows and answers as in the look before`.

What the 32 looks show. Around every line of a workspace that was typed right (show, archive, export, import done, stopped or refused, delete-memory, restore, erase-record, on the workspace's own root and on the other) the neighbours' census, rows and answers are equal: 25 of the 32 looks repeat the look before or stand first in their log. The seven that differ (L03, L03b, M00b, M03, N03, N04, P04), by their four causes:

1. L03 and L03b (root d): at L03 the count of rows rose from 83 to 107 for `alpha-2` with equal answers. These are rows of `kernel.outbox`, which the daemon writes and takes by itself; L03b is the same state read without that table (79 rows), as every later look is, and the control L03c, 15 s later with no line typed, is equal to it. A dump of root d at the seat's end holds 0 rows of `kernel.outbox`, where L03 had 28 for `alpha-2`, with no line typed on `alpha-2` between. For root d the first look without `kernel.outbox` is therefore L03b, behind the first import; roots h and k have such a look before and behind their first import (N00 and N01, P01 and P02), equal.
2. M00b (root f, a control with no line typed, 13 s behind the seeding): 63 rows became 79 for `beta` with equal answers; the store was still writing the rows behind the seeding statements. Every later look of roots f and e is equal to M00b.
3. M03 and N03 (root f): the answers of `Alpha` changed because the seat archived `Alpha` to hand it over (W2-R027); it is a target there, no neighbour.
4. N03 and N04 (root h), P04 (root k): `gamma` is the target of the slip (an import under its id, then three erases): 36 rows, then 39, then 42, its answers to its own marker equal throughout. The finding `OUTSIDE-use-an-import-under-an-id-in-use-joins-two-workspaces` is this case.

So a neighbour's rows or answers moved by a line of another workspace in 1 case of the walk, the slip of the id, and in 0 cases where the line named the workspace that was meant.

### `looks-w1.log`: roots a and b

```
22:16:37 L00 before anything | a:alpha=13/3o a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o b:alpha=9/1o b:gamma=4/0o b:alpha-from-a=0/0o b:Q/proj=0/0o b:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): a:beta a8dfd56de3ae/79 b31c4580c5b3 | a:Alpha c72040e92040/28 031affd0ae08 | a:P/proj2 e262c8e04c75/52 fc4cf63ab05d | b:alpha 58a4e33944e4/79 d06d129f6fc5 | b:gamma 20db86a87f5d/36 7eacb309079f | b:Q/proj2 61977965867f/20 56d205ff2b10
22:16:57 L00b control: 20 s later, no line typed | a:alpha=13/3o a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o b:alpha=9/1o b:gamma=4/0o b:alpha-from-a=0/0o b:Q/proj=0/0o b:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:17:24 L01 behind archive+export on a and the first import on b (R001-R007) | a:alpha=13/3a a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o b:alpha=9/1o b:gamma=4/0o b:alpha-from-a=0/0o b:Q/proj=0/0o b:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:57:34 L07 a and b at the seat's end (b: the import of 300 under the id big, an interrupt and its finish; a: the README's ws-1 written and exported) | a:alpha=2/0o a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o b:alpha=9/1o b:gamma=4/0o b:alpha-from-a=0/0o b:Q/proj=0/0o b:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
```

### `looks-wd.log`: roots a and d

```
22:18:40 L02 roots a and d: before the import on d | a:alpha=13/3a a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): a:beta a8dfd56de3ae/79 b31c4580c5b3 | a:Alpha c72040e92040/28 031affd0ae08 | a:P/proj2 e262c8e04c75/52 fc4cf63ab05d | d:alpha-2 682046f0a8ea/83 6db0408f8d5d | d:gamma b183899d5dd5/37 7eacb309079f | d:Q/proj2 d726c72291eb/21 b06cd1333045
22:18:49 L03 behind the first import on d (no --principal) | a:alpha=13/3a a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): a:beta a8dfd56de3ae/79 b31c4580c5b3 | a:Alpha c72040e92040/28 031affd0ae08 | a:P/proj2 e262c8e04c75/52 fc4cf63ab05d | d:alpha-2 009c43bd54b0/107 6db0408f8d5d | d:gamma ed69b13f0d70/49 7eacb309079f | d:Q/proj2 b092a6e00c66/27 b06cd1333045
22:19:20 L03b the same state as L03, rows now without kernel.outbox | a:alpha=13/3a a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): a:beta a8dfd56de3ae/79 b31c4580c5b3 | a:Alpha c72040e92040/28 031affd0ae08 | a:P/proj2 e262c8e04c75/52 fc4cf63ab05d | d:alpha-2 a91e8f11599a/79 6db0408f8d5d | d:gamma 3fc759ce25d7/36 7eacb309079f | d:Q/proj2 75f5d6b2ddb2/20 b06cd1333045
22:19:36 L03c control: 15 s later, no line typed | a:alpha=13/3a a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:20:37 L04 behind the imports with --principal on d (R012-R020) | a:alpha=13/3a a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:21:18 L05 behind the giving root's end (delete-memory, restore) | a:alpha=0/0o a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:25:21 L06 a and d behind the way back's two stopped imports on a and d's export to i | a:alpha=1/0o a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:57:35 L08 a and d at the seat's end (d: ws-1 read in twice; a: two writes under the ended id) | a:alpha=2/0o a:beta=9/1o a:Alpha=3/0o a:P/proj=7/1o a:P/proj2=6/0o d:alpha-2=9/1o d:gamma=4/0o d:alpha-from-a=0/0o d:Q/proj=0/0o d:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
```

### `looks-w2.log`: roots f and e

```
22:22:04 M00 world 2 (giving f, receiving e whose own alpha holds the names m05, m08 and p01): before anything | f:alpha=13/3o f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1o f:P/proj2=6/0o e:alpha=3/1o e:gamma=4/0o e:alpha-from-a=0/0o e:Q/proj=0/0o e:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): f:beta 945f4505564a/63 b31c4580c5b3 | f:Alpha bf19a80c01ba/22 031affd0ae08 | f:P/proj2 936df8785d25/40 9f0dfeed5158 | e:alpha b37d9b87ae0d/27 4ba56cbfb8f0 | e:gamma 49cb55b8a830/28 7eacb309079f | e:Q/proj2 6999508fb0bb/16 dabea5b10c4f
22:22:17 M00b control, no line typed | f:alpha=13/3o f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1o f:P/proj2=6/0o e:alpha=3/1o e:gamma=4/0o e:alpha-from-a=0/0o e:Q/proj=0/0o e:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): f:beta 26fdade4fbd6/79 b31c4580c5b3 | f:Alpha e1069ad850f3/28 031affd0ae08 | f:P/proj2 b5833ddf1093/52 9f0dfeed5158 | e:alpha 79a7abe8c870/31 4ba56cbfb8f0 | e:gamma dde2c1ca39f3/36 7eacb309079f | e:Q/proj2 9f9bd3fafd17/20 dabea5b10c4f
22:22:18 M01 behind archive, export on f and the stopped import on e | f:alpha=13/3a f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1o f:P/proj2=6/0o e:alpha=3/1o e:gamma=4/0o e:alpha-from-a=4/0o e:Q/proj=0/0o e:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:25:21 M02 e again, behind everything typed on f | f:alpha=15/4a f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1o f:P/proj2=6/0o e:alpha=3/1o e:gamma=4/0o e:alpha-from-a=4/0o e:Q/proj=0/0o e:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:31:23 M03 e behind the delete of the half and two stopped imports | f:alpha=15/4a f:beta=9/1o f:Alpha=3/0a f:P/proj=7/1a f:P/proj2=6/0o e:alpha=3/1o e:gamma=4/0o e:alpha-from-a=0/0o e:Q/proj=0/0o e:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): f:beta 26fdade4fbd6/79 b31c4580c5b3 | f:Alpha e1069ad850f3/28 5bb8b39a3d46 | f:P/proj2 b5833ddf1093/52 9f0dfeed5158 | e:alpha 79a7abe8c870/31 4ba56cbfb8f0 | e:gamma dde2c1ca39f3/36 7eacb309079f | e:Q/proj2 9f9bd3fafd17/20 dabea5b10c4f
22:57:36 M04 f and e at the seat's end | f:alpha=14/4a f:beta=9/1o f:Alpha=3/0a f:P/proj=7/1a f:P/proj2=6/0o e:alpha=3/1o e:gamma=4/0o e:alpha-from-a=0/0o e:Q/proj=0/0o e:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
```

### `looks-w2h.log`: roots f and h

```
22:23:54 N00 giving f (alpha archived, exported), receiving h: before the import | f:alpha=13/3a f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1o f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=4/0o h:alpha-from-a=0/0o h:Q/proj=0/0o h:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): f:beta 26fdade4fbd6/79 b31c4580c5b3 | f:Alpha e1069ad850f3/28 031affd0ae08 | f:P/proj2 b5833ddf1093/52 9f0dfeed5158 | h:alpha-2 1c1843fae4ef/79 6db0408f8d5d | h:gamma 3648f362dd3f/36 7eacb309079f | h:Q/proj2 168e0bc22dca/20 ecaea61c80d3
22:25:20 N01 behind three files f->h (R008-R020 of walk2): two imports done, one refused | f:alpha=15/4a f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1o f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=4/0o h:alpha-from-a=0/0o h:Q/proj=0/0o h:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:25:38 N02 behind the project's hand-over f:P/proj -> h:Q/proj | f:alpha=15/4a f:beta=9/1o f:Alpha=3/0o f:P/proj=7/1a f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=4/0o h:alpha-from-a=0/0o h:Q/proj=7/1o h:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:25:54 N03 behind the import of f:Alpha under h:gamma | f:alpha=15/4a f:beta=9/1o f:Alpha=3/0a f:P/proj=7/1a f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=7/0o h:alpha-from-a=0/0o h:Q/proj=7/1o h:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): f:beta 26fdade4fbd6/79 b31c4580c5b3 | f:Alpha e1069ad850f3/28 5bb8b39a3d46 | f:P/proj2 b5833ddf1093/52 9f0dfeed5158 | h:alpha-2 1c1843fae4ef/79 6db0408f8d5d | h:gamma 352f235f34b2/39 7eacb309079f | h:Q/proj2 168e0bc22dca/20 ecaea61c80d3
22:26:26 N04 behind the three erases under h:gamma and the stopped import under h:Alpha | f:alpha=15/4a f:beta=9/1o f:Alpha=3/0a f:P/proj=7/1a f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=4/0o h:alpha-from-a=0/0o h:Q/proj=7/1o h:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): f:beta 26fdade4fbd6/79 b31c4580c5b3 | f:Alpha e1069ad850f3/28 5bb8b39a3d46 | f:P/proj2 b5833ddf1093/52 9f0dfeed5158 | h:alpha-2 1c1843fae4ef/79 6db0408f8d5d | h:gamma 46f079b743a8/42 7eacb309079f | h:Q/proj2 168e0bc22dca/20 ecaea61c80d3
22:37:39 N05 behind the fourth file (R045-R054 of walk2) | f:alpha=14/4a f:beta=9/1o f:Alpha=3/0a f:P/proj=7/1a f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=4/0o h:alpha-from-a=0/0o h:Q/proj=7/1o h:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:57:37 N06 f and h at the seat's end | f:alpha=14/4a f:beta=9/1o f:Alpha=3/0a f:P/proj=7/1a f:P/proj2=6/0o h:alpha-2=9/1o h:gamma=4/0o h:alpha-from-a=0/0o h:Q/proj=7/1o h:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
```

### `looks-replay-r1.log`: roots j and k

```
22:29:15 P00 before anything | j:alpha=13/3o j:beta=9/1o j:Alpha=3/0o j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): j:beta c47263bc9620/79 b31c4580c5b3 | j:Alpha 22098d78bc67/28 031affd0ae08 | j:P/proj2 45d623d7744b/52 d7e1d5993df1 | k:alpha-2 e3c6b10bcc36/79 6db0408f8d5d | k:gamma 589703a0c5f5/36 7eacb309079f | k:Q/proj2 9c19b4dad374/20 02f65d0cb460
22:29:21 P00b control, no line typed | j:alpha=13/3o j:beta=9/1o j:Alpha=3/0o j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:29:22 P01 behind archive and export on the giving root | j:alpha=13/3a j:beta=9/1o j:Alpha=3/0o j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:29:23 P02 behind the imports on the clean receiving root | j:alpha=13/3a j:beta=9/1o j:Alpha=3/0o j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:29:28 P03 behind the way back and the giving root's end | j:alpha=0/0o j:beta=9/1o j:Alpha=3/0o j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
22:29:46 P04 behind the delete, the stopped imports, the slip and its erases on the receiving root (gamma is the slip's own target) | j:alpha=0/0o j:beta=9/1o j:Alpha=3/0a j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   neighbours, rows(sha/count) answers(sha): j:beta c47263bc9620/79 b31c4580c5b3 | j:Alpha 22098d78bc67/28 5bb8b39a3d46 | j:P/proj2 45d623d7744b/52 d7e1d5993df1 | k:alpha-2 e3c6b10bcc36/79 6db0408f8d5d | k:gamma 1e237c4601f8/42 7eacb309079f | k:Q/proj2 9c19b4dad374/20 02f65d0cb460
22:57:38 P05 j and k at the seat's end (j: two writes under the ended id) | j:alpha=1/0o j:beta=9/1o j:Alpha=3/0a j:P/proj=7/1o j:P/proj2=6/0o k:alpha-2=9/1o k:gamma=4/0o k:alpha-from-a=0/0o k:Q/proj=0/0o k:Q/proj2=2/0o 
   = neighbours: rows and answers as in the look before
```
