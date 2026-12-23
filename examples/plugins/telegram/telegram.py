"""Messages to a Telegram bot. Reads one request (JSON) on its input and prints one answer (JSON).

The secret TELEGRAM_TOKEN is the bot's token. The setting `server` is for tests.
"""
import json
import os
import sys
import urllib.error
import urllib.request

request = json.load(sys.stdin)
token = os.environ.get("TELEGRAM_TOKEN", "").strip() or sys.exit("the secret TELEGRAM_TOKEN is missing")
server = request["settings"].get("server") or "https://api.telegram.org"


def ask(method, **fields):
    q = urllib.request.Request(f"{server}/bot{token}/{method}", json.dumps(fields).encode(), {"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(q, timeout=30) as r:
            a = json.load(r)
    except urllib.error.HTTPError as e:
        # Telegram says in the body what is wrong. The address has the token in it and is not shown.
        try:
            a = json.load(e)
        except ValueError:
            a = {"description": f"it answered {e.code}"}
    except OSError as e:
        sys.exit(f"Telegram cannot be reached: {getattr(e, 'reason', e)}")
    if not a.get("ok"):
        raise LookupError(a.get("description") or "it gave no reason")
    return a["result"]


def message():
    state = request.get("state") or {}
    try:
        updates = ask("getUpdates", offset=state.get("next", 0), timeout=0, allowed_updates=["message"])
    except LookupError as e:
        sys.exit(f"Telegram: {e}")
    events = []
    for u in updates:
        m = u.get("message") or {}
        who, text = m.get("from") or {}, m.get("text") or m.get("caption")
        # What is no text (a picture, somebody who joined) and what other bots write is passed over.
        if not text or who.get("is_bot") or "id" not in who:
            continue
        chat = str(m["chat"]["id"])
        events.append({
            "id": f"{chat}/{m['message_id']}",
            "from": str(who["id"]),
            "name": " ".join(x for x in (who.get("first_name"), who.get("last_name")) if x),
            "conversation": chat + (f"/{m['message_thread_id']}" if m.get("is_topic_message") else ""),
            "text": text,
        })
    # Telegram forgets what is before `offset`; it is told only the next time, when Hobsmith has kept these.
    return {"events": events, "state": {"next": updates[-1]["update_id"] + 1} if updates else None}


def reply():
    i = request["input"]
    chat, _, topic = i["conversation"].partition("/")
    # Telegram takes 4096 characters at most, counted in UTF-16.
    text, parts = i["text"], []
    while text:
        n = min(len(text), 2000)
        if n < len(text):
            n = max(text.rfind("\n", 1000, n), text.rfind(" ", 1000, n)) + 1 or n
        parts.append(text[:n])
        text = text[n:]
    to = i["answers"].rpartition("/")[2]
    for n, part in enumerate(parts):
        fields = {"chat_id": int(chat), "text": part}
        if topic:
            fields["message_thread_id"] = int(topic)
        if n == 0 and to.isdigit():
            fields["reply_parameters"] = {"message_id": int(to), "allow_sending_without_reply": True}
        try:
            ask("sendMessage", **fields)
        except LookupError as e:
            return {"ok": False, "message": f"Telegram: {e}" + (f" ({n} of {len(parts)} parts were sent)" if n else "")}
    return {"ok": True, "message": "sent"}


print(json.dumps(message() if request.get("event") == "message" else reply() if request.get("action") == "reply" else sys.exit("not a request this plugin knows")))
