#!/usr/bin/env bash
# Writes the result of one `ci.yml` push run as the commit status
# `ci / landing` on every landing that the run is the first to answer for.
#
# A landing is a first-parent commit of `main`. A push run that waits is
# cancelled when a newer one arrives, so the next run tests its landing
# together with the newer ones. The walk goes back from the checked-out commit
# and stops at a landing that another run answered for, and at one from before
# this script. A landing keeps its first verdict: a later green run leaves a red
# one red. The verdict is of the whole batch as it stands at its newest commit.
#
# Each call is tried three times. The oldest landing is written first, so where
# all three fail, the landings with no verdict are the newest ones, and the next
# run answers for them with its own result.
#
# Environment: NEEDS (the `needs` context as JSON), RUN_URL, GITHUB_REPOSITORY,
# and GH_TOKEN with `statuses: write`.
set -euo pipefail

context="ci / landing"
answered="[.[] | select(.context == \"$context\")][0].target_url // \"\""

api() {
  local try
  for try in 1 2 3; do
    if gh api "$@"; then return 0; fi
    if [ "$try" -lt 3 ]; then sleep "$try"; fi
  done
  return 1
}

landings=()
walk=$(git rev-list --first-parent --max-count=100 HEAD)
for sha in $walk; do
  if [ -z "$(git ls-tree --name-only "$sha" scripts/write-landing-verdicts.sh)" ]; then break; fi
  by=$(api "repos/$GITHUB_REPOSITORY/commits/$sha/statuses?per_page=100" --jq "$answered")
  # A rerun writes over its own verdicts and over no other run's.
  if [ -n "$by" ] && [ "$by" != "$RUN_URL" ]; then break; fi
  landings=("$sha" "${landings[@]}")
done

failed=$(jq -r '[to_entries[] | select(.value.result != "success") | "\(.key) \(.value.result)"] | join(", ")' <<<"$NEEDS")
state=success
if [ -n "$failed" ]; then state=failure; fi
description="${#landings[@]} landing(s) tested together at $(git rev-parse --short=9 HEAD)"
if [ -n "$failed" ]; then description+=": $failed"; fi

# GitHub refuses a description longer than 140 characters.
for sha in "${landings[@]}"; do
  api --silent --method POST "repos/$GITHUB_REPOSITORY/statuses/$sha" \
    -f state="$state" -f context="$context" \
    -f description="${description:0:140}" -f target_url="$RUN_URL"
  echo "$sha $state: $description"
done
