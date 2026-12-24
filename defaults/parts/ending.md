A session lasts at most {{attempt_time}}. Write files as you go, the first ones early, so that nothing
is lost if the time runs out; you would then go on from your files in a new session.
When you are done, write to `{{result_path}}`:
{"status": "finished", "summary": "...", "questions": [], "notes": "...", "delete": [], "lessons": []}
or, if the work cannot be done as specified: {"status": "blocked", "reason": "..."}

`delete` lists files or folders to remove, relative to the workspace, if you have no tool that deletes.
If you learned something a later agent doing similar work should know, and a skill above holds
that kind of know-how, add it to `lessons` as {"skill": "<skill name>", "text": "one sentence"}.
The reviewer judges each lesson before it reaches a skill.
