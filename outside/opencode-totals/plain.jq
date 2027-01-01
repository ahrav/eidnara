# Rows 1, 2 and 4 of a plain record, and the terminal part of row 5, one line each.
def yes: if . then "yes" else "NO" end;
def money: .store.cost | tostring;
"row1 store-columns=\(.row1.storeColumns | length) patch=\(.row1.patchStatus)"
  + " rise-is-the-figure store=\(.row1.riseIsTheFigure.store | yes) api=\(.row1.riseIsTheFigure.api | yes)"
  + " stats-cost \(.row1.before.stats["Total Cost"])->\(.row1.after.stats["Total Cost"])"
  + " stats-input \(.row1.before.stats.Input)->\(.row1.after.stats.Input)"
  + " stats-model-table-costs [\(.row1.before.stats["Model table costs"])]->[\(.row1.after.stats["Model table costs"])]"
  + " terminal [\(.row1.before.terminal | join(" | "))] -> [\(.row1.after.terminal | join(" | "))]"
  + " held-behind-turn-3-and-restart=\((.row1.testMinusControl.store.cost == .figure.cost and .row1.afterRestartOfOpenCode.store == .row1.afterTurnThree.store) | yes)",
"row2 turn-2-same-as-control=\(.row2.turnTwoBeforeThePart.equal | yes)"
  + " turn-3-same-as-control=\(.row2.turnThreeBehindThePart.equal | yes)"
  + " bytes=\(.row2.turnThreeBehindThePart.test.bytes) sha256=\(.row2.turnThreeBehindThePart.test.sha256[0:16])"
  + " text-part-shows=\(.row2.turnThreeBehindATextPart.equal | not | yes)",
"row4 undo: after \(.row4.undo.afterTheUndo | money) parts=\(.row4.undo.afterTheUndo.figureParts),"
  + " after the next turn \(.row4.undo.afterTheNextTurn | money) parts=\(.row4.undo.afterTheNextTurn.figureParts);"
  + " fork: \(.row4.fork.fork | money) parts=\(.row4.fork.fork.figureParts), original \(.row4.fork.original | money);"
  + " compaction: \(.row4.compaction.before | money)->\(.row4.compaction.afterTheCompaction | money) parts=\(.row4.compaction.afterTheCompaction.figureParts);"
  + " export: exit=\(.row4.export.export.status) cost=\(.row4.export.export.info.cost) parts=\(.row4.export.export.figureParts)",
(.row5OwnMessageInTheTerminal | to_entries[] |
  "row5-own-message-in-the-terminal \(.key): total \(.value.total | money) shown=\(.value.transcriptOnScreenChanged | yes)"
  + " undo-takes=\(.value.undoTakes) (\(.value.undoScreenLine))")
