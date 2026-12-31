#!/bin/bash
# Stands first on the PATH of one e2e run of the outside seat h397: starts OpenCode 1.19.6 without the log path that
# the repository's harness names, so that the plugin writes its log where a person's launch writes it.
exec env -u EIDNARA_LOG_PATH /home/tsw/.local/lib/node_modules/opencode-ai/bin/opencode.exe "$@"
