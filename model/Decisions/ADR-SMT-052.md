---
type: ADR
id: ADR-SMT-052
name: "Skills and templates are built from parts, serve author and judge alike, and show what they are worth"
status: accepted
---

## Context

The owner on 24 December 2026: "think of more design ideas for the skills and templates". What a night with the press office of the website showed (23 templates, 20 skills, 104 briefs in the journal):

- **The same words stand in many templates.** 28 long lines stand in two or more of them, most of them in five: how to end, what may be changed, how a result file looks. Who mends one forgets four.
- **Author and judge learn different things.** That a section must not say its own heading again went into the skill of the chief editor. The writer never got it, wrote it again, and was sent back for it.
- **"Check before finishing" is a request.** Of 20 skills two name a command there, and nobody knows whether it was run.
- **Skills come too often.** The skill on writing guides was in each of the 26 briefs of the writer; one page was a guide.
- **Nobody can see a brief before it costs a session.** What an agent will be told, and why, shows only in the workspace afterwards.
- **What a skill or a lesson is worth is not known.** The journal has the data (the skills and the verdict of each brief) and no command that reads it.

## Decision

In this order, each of use by itself:

1. **See it: `hobsmith brief <item> [<step>]`** prints the brief that an agent would get now, and beside it why: which skills and why (role, path, fact), which were left out for want of room, which sections and which variant. Nothing runs.
2. **Parts: `{{> name}}`** puts `hobsmith/parts/<name>.md` into a template or a skill. A part may hold placeholders and conditions, and no other part. `init` brings the parts that every template needs: how to end, what may be changed, the result file.
3. **Facts of the project: `[facts]` in `project.toml`**, such as `language = "Rust"` and `test = "cargo test"`, are placeholders `{{facts.test}}` in templates, parts **and skills**. So a skill can be taken from one project to the next. What a skill may use stays this closed list; an unknown name is an error in `hobsmith check`.
4. **One skill, two readers.** The author gets `## Steps`, the judge `## Judge by`, both from one file; what is under neither goes to both. `for` says who is which (`authors`, `judges`). A rule is written once and holds on both sides.
5. **A skill can bring its check.** `check = "<name of a check of components.toml>"` in the head puts that check into the gate of every result that was made with the skill. What can be computed is not asked for in words.
6. **What it is worth: `hobsmith skills`** shows for each skill and lesson how often it was given, how often results made with it went back, and which were never given. Variants that take turns are compared. It counts and claims no cause; with few cases it says so.

The rules stay what they are: matches and substitutions, no expressions, no code; the same inputs give the same bytes; no agent changes these files by itself.

## Consequences

- Shorter templates, and one place for each rule. A reader has to open a part to see the whole; 1 shows it put together.
- 3 changes what the manual says: until now placeholders are not filled in skills.
- The version of a brief covers its parts and facts.
- 6 can mislead: a skill for hard work goes with more send-backs. The command says so.

## Alternatives

- **A template language** such as Jinja: loops and expressions would make of a brief a program that has to be tested. Not taken.
- **Letting the model choose its skills** from a list: cheaper briefs, but what an agent does not know that it needs, it does not ask for. Listed skills do this already for what does not fit.
- **Taking skills from elsewhere** in the format `SKILL.md`, which other tools use: useful, and a matter of its own; the head differs only in `for` and `when`.

## Accepted

By the owner on 24 December 2026 ("Yes to all"), to be built with 1 first and then 4.

Built on 24 December 2026: 1 (PI-SMT-110), 2 (PI-SMT-112), 3 (PI-SMT-113), 4 (PI-SMT-111), 5 (PI-SMT-114) and 6 (PI-SMT-115).
