### The fourteen unsent names closed: each cell against a cell of the final run in the same arm

Each line: the rig and the arm, the count of places (a word of a door, in a file or a column, at a search) that the cell of the closed build holds, how many differ from the cell of the final run on `e35d9790b`, and the acts of the scripted day that failed. The doors `up`, `ss` and `as` are the closed ones and are left out, with `td`, whose place depends on the `state_sync` behind it, and the write-ahead logs, whose content depends on a checkpoint.

```
gw gw-memoff: 5 places; differ 0; acts failed: 0
gw gw-on: 5 places; differ 0; acts failed: 0
gw gw-projoff: 5 places; differ 0; acts failed: 0
pi all: 357 places; differ 0; acts failed: 0
pi capoff: 279 places; differ 0; acts failed: 0
pi default: 304 places; differ 0; acts failed: 0
pi memoff: 247 places; differ 0; acts failed: 0
pi profile: 344 places; differ 0; acts failed: 0
pi projoff: 247 places; differ 0; acts failed: 0
pi quiet: 93 places; differ 0; acts failed: 0
pi split: 252 places; differ 0; acts failed: 0
pi splitoff: 162 places; differ 0; acts failed: 0
pi splitquiet: 93 places; differ 0; acts failed: 0
wire memoff: 10 places; differ 0; acts failed: 0
wire on: 16 places; differ 0; acts failed: 0
```

The two OpenCode cells:

```
done oc on cc0011: ok; requests {"count":3,"withTheLine":0,"doorsInAll":{"ty":1}}; places of the line: none
done oc memoff cc0012: ok; requests {"count":3,"withTheLine":0,"doorsInAll":{"ty":1}}; places of the line: none
```
