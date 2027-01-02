#!/usr/bin/env bash
# usage: scripts/message.sh subject|body < text (subject: one line of at most 72 opening with an -ing word; body: one line of at most 120; merge: one line of at most 120; branch: lowercase words joined by hyphens, the first ending in -ing; none may hold markup, links or tool attribution)
set -euo pipefail
kind=${1:-}
case $kind in
  subject) max=72 ;;
  body | merge) max=120 ;;
  branch) max=72 ;;
  *) echo "usage: scripts/message.sh subject|body|merge|branch < text"; exit 2 ;;
esac
text=$(cat)
bad=0
attribution='claude|anthropic|chatgpt|openai|copilot|gemini|co-authored-by|generated (with|by)|assisted-by|session_[0-9a-z]+|\b(AI|LLM)[- ](generated|assisted|written|authored)\b|\b(by|with|from|using) (an? )?(AI|LLM)\b'
if grep -niE "$attribution" <<< "$text"; then echo "tool attribution above"; bad=1; fi
if grep -nP '[^\x09\x20-\x7e]' <<< "$text"; then echo "non-printable or non-ASCII text above"; bad=1; fi
if grep -nE '[[:blank:]]$' <<< "$text"; then echo "trailing whitespace above"; bad=1; fi
lines=$(grep -c . <<< "$text" || [ $? -eq 1 ])
longest=$(awk '{ if (length > n) n = length } END { print n + 0 }' <<< "$text")
if [ "$lines" -ne 1 ] || [ "$longest" -gt "$max" ]; then
  echo "$kind must be one line of at most $max characters (has $lines lines, longest $longest)"; bad=1
fi
markup='[`*<>{}|\\]|\[|\]|__|~~|^#|https?://|&[a-z]+;'
if [ "$kind" != branch ] && grep -nE "$markup" <<< "$text"; then echo "markup, markdown or a link above: write plain English"; bad=1; fi
not_doing='^(bring|thing|string|spring|swing|sting|cling|fling|sling|wring|nothing|something|anything|everything|during|morning|evening|ceiling)$'
if [ "$kind" = branch ]; then
  first=${text%%-*}
  if ! [[ $text =~ ^[a-z]+ing(-[a-z0-9.]+)+$ ]] || [[ $first =~ $not_doing ]]; then
    echo "branch must say what it adds, in lowercase words joined by hyphens, the first ending in -ing, such as adding-commit-hooks (is: $text)"; bad=1
  fi
fi
if [ "$kind" = subject ]; then
  first=${text%%[[:space:]]*}
  if ! [[ $first =~ ^[[:upper:]][[:lower:]-]*[[:lower:]]ing$ ]] || [[ ${first,,} =~ $not_doing ]]; then
    echo "subject must open with what the change is doing, one capitalised word ending in -ing such as Adding, Fixing or Updating (opens with: $first)"; bad=1
  fi
fi
exit $bad
