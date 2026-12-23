---
type: PlanningItem
id: PI-SMT-060
name: "Recognise a step cut off by a silence limit shorter than the agent's longest step"
status: todo
itemType: task
parent: PI-SMT-036
---

OpenCode prints no event while its model generates one step, such as writing a whole source file.
A local model at about 100 tokens a second can take longer than five minutes for that step. With
the profile's `silence = "5m"`, Sysmith's supervisor stopped the agent in the middle of the step,
and the drive reported "ended without changing anything or writing its result file" and retried;
every retry was stopped the same way.

Make it visible and avoid it:

- Report a silence stop as its own exit class, `silent`, with the time of the last event and the
  step that was running, instead of folding it into an agent error. (The retry message now shows
  the supervisor's detail, which was the quick fix.)
- Do not retry a silent stop unchanged: tell the next attempt to write large files in parts, or
  go to the owner.
- `sysmith check` warns when a profile's silence limit is shorter than the time its model would
  need for one step of `context_budget × brief_share` output tokens at the profile's measured
  speed, once that speed is recorded.

**Evidence.** PI-EX-045 (six attempts) and PI-EX-048 (seven) ended exactly 302 s after their last
step began. The first diagnosis blamed OpenCode's request limits and raised them in the first product's
`opencode.json`, which changed nothing; the cause was the profile's own silence limit, now 20
minutes for the first product's Qwen profile.
