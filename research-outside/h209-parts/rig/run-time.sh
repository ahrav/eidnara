#!/bin/bash
# Seat h209: eight cells of the main table alone on the host, three times, for the spread of a pass's time.
SCR=${H209_SCRATCH:?a scratch directory of your own}
n=200
for rep in 1 2 3; do
  for spec in "pi text" "pi img5m" "pi text5m" "pi paste5m" "opencode text" "opencode img5m" "opencode text5m" "opencode paste5m"; do
    n=$((n+1))
    "$(dirname "$0")/run-long.sh" $n $spec on time$rep --fixture $SCR/fixture-tip
  done
done
echo done > $SCR/time.done
