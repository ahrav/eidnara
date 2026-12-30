#!/bin/bash
# where.sh <ws> <dir or ->: the members of a seeding statement that name the workspace.
if [ "$2" = "-" ]; then printf '"workspace":"%s","existing_project":false' "$1"; else printf '"workspace":"%s","directory":"%s","existing_project":true' "$1" "$2"; fi
