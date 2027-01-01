#!/bin/sh
# stub-model.sh <system file>: stands in for the host's model. It reads the piece's prompt on standard input and
# answers in the format that the extraction system text ends with: every message of role user is kept whole as a
# lasting rule that the user stated, every other message gets an empty list. It is no model: it judges nothing.
jq -c '{version:1,decisions:[.messages[] | {message_id:.id, memories:(if .role=="user" then [{category:"PROJECT_RULES",content:.text,quote:.text,lifetime:"lasting",speaker:"user"}] else [] end)}]}'
