# Outside seat h380: the Kernel's tables by what can write them in the shipped binary.
# kernel-tables.txt: the 42 tables of crates/kernel/src/schema.rs at 7230f25668 (CREATE TABLE).
# kernel-inserts.txt: each INSERT or REPLACE INTO a table in crates/kernel/src outside test modules, as
#   table <TAB> file:line <TAB> enclosing function (the nearest `fn` above the line).
# A table counts as written by the binary where one of its writers is in the function list of the linker census
# (~/research/outside/linker-census/run/kernel-unlinked.txt lists those that are not).
