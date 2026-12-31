#!/usr/bin/env bash
# prints the shape of the main request of one turn of a record
f=$1; turn=$2
awk -v t="\"turn\": \"$turn\"" 'index($0,t){on=1} on&&/"kind": "main"/{main=1} on&&main&&/"shape": \[/{p=1;next} p&&/^ *\],?$/{exit} p{print}' "$f" | cut -c1-210
