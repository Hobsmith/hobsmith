# A failing item's clear case (ADR-SMT-026), for the `failing` node of a workflow.
# Reads the walk's facts from $HOBSMITH_EVENT and prints one verdict as JSON on its last line.
path=$(tr -d '\n' < "$HOBSMITH_EVENT")
visits=$(printf '%s' "$path" | grep -o '"author: [a-z_]*"' | grep -vc '"author: limit"')
broke=$(printf '%s' "$path" | grep -o '"author: failed"' | wc -l)
if [ "$visits" -gt 0 ] && [ "$visits" -eq "$broke" ]; then
  echo '{"verdict": "go_on", "reason": "every attempt broke off without a result: the agent or its service failed, not the item"}'
else
  echo '{"verdict": "defer", "reason": "the attempts produced results that did not pass; the split agent decides"}'
fi
