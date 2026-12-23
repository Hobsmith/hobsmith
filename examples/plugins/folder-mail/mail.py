"""A mailbox made of folders. Reads one request (JSON) on its input and prints one answer (JSON).

The setting `folder` says where `in/` and `out/` are. A mail is a file as mail programs save it (.eml).
"""
import email
import email.message
import email.policy
import json
import os
import re
import sys

request = json.load(sys.stdin)
folder = os.path.expanduser(request["settings"].get("folder") or sys.exit("the setting `folder` is missing"))


def one_line(text):
    # A line break in a header would let its writer add headers of their own.
    return re.sub(r"[\r\n]+", " ", text or "").strip()


def mails():
    where = os.path.join(folder, "in")
    for name in sorted(os.listdir(where)) if os.path.isdir(where) else []:
        if name.startswith(".") or not name.endswith(".eml"):
            continue
        with open(os.path.join(where, name), "rb") as f:
            yield name, email.message_from_binary_file(f, policy=email.policy.default)


def message():
    events = []
    for name, m in mails():
        body = m.get_body(preferencelist=("plain", "html"))
        # The same mail is the same event, whatever its file is called. All are told each time: Hobsmith knows which are new.
        me = one_line(m["Message-ID"]) or name
        events.append({
            "id": me,
            "title": one_line(m["Subject"]),
            "text": body.get_content() if body else "",
            "from": one_line(m["Reply-To"] or m["From"]) or "unknown",
            # The mail that the thread began with.
            "conversation": (one_line(m["References"]) or one_line(m["In-Reply-To"]) or me).split()[0],
            "data": {"date": one_line(m["Date"])},
        })
    return {"events": events}


def reply():
    i = request["input"]
    m = email.message.EmailMessage()
    subject = next((one_line(x["Subject"]) for name, x in mails() if (one_line(x["Message-ID"]) or name) == i["answers"]), "")
    m["To"], m["Subject"] = one_line(i["to"]), re.sub(r"^(?:Re: *)*", "Re: ", subject, flags=re.I)
    m["In-Reply-To"], m["References"] = one_line(i["answers"]), one_line(i["conversation"])
    m.set_content(i["text"])
    where = os.path.join(folder, "out")
    os.makedirs(where, exist_ok=True)
    path = os.path.join(where, re.sub(r"[^\w.-]", "_", request["key"]) + ".eml")
    # Whole or not at all.
    with open(path + ".part", "wb") as f:
        f.write(bytes(m))
    os.replace(path + ".part", path)
    return {"ok": True, "message": f"written to {path}"}


print(json.dumps(message() if request.get("event") == "message" else reply() if request.get("action") == "reply" else sys.exit("not a request this plugin knows")))
