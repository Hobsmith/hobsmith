//! The execution journal (ADR-SMT-002): attempts, verdicts and usage, in SQLite, local to the
//! machine. Nothing needed to continue the project is only here.

use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

pub const SCHEMA_VERSION: i64 = 4;

pub struct Journal {
    db: Connection,
    /// The product's event stream next to the journal (ADR-SMT-030); none in memory.
    events: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct NewAttempt {
    pub item: String,
    pub step: String,
    pub profile: String,
    pub ecosystem: String,
    pub model: String,
    pub prompt_version: String,
    pub base_commit: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Attempt {
    pub id: i64,
    pub item: String,
    pub step: String,
    pub number: i64,
    pub profile: String,
    pub exit_class: Option<String>,
    pub result_status: Option<String>,
    pub result_commit: Option<String>,
}

/// One unit of usage. `value: None` means the ecosystem did not report it (ADR-SMT-018).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Usage {
    pub unit: String,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Verdict {
    pub item: String,
    pub check: String,
    pub sort: String,
    pub verdict: String,
    pub judged: String,
    pub evidence: String,
}

/// An event that a plugin brought in (ADR-SMT-048).
#[derive(Debug, Clone, Default, PartialEq, Serialize, serde::Deserialize)]
pub struct Incoming {
    pub id: i64,
    /// `<plugin>/<event>`, and the event's own id there.
    pub source: String,
    pub key: String,
    pub title: String,
    pub payload: serde_json::Value,
    pub task: String,
}

/// Something a plugin was asked to do: `waiting` for a person, `allowed`, `refused`, `running`, `done` or `failed`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Deed {
    pub id: i64,
    pub task: String,
    pub action: String,
    pub input: serde_json::Value,
    pub status: String,
    pub by: Option<String>,
    pub note: String,
    pub at: String,
}

fn row_deed(r: &rusqlite::Row) -> rusqlite::Result<Deed> {
    Ok(Deed { id: r.get(0)?, task: r.get(1)?, action: r.get(2)?, input: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or_default(), status: r.get(4)?, by: r.get(5)?, note: r.get(6)?, at: r.get(7)? })
}

impl Journal {
    /// Open the journal at `path`, creating it if needed.
    pub fn open(path: &Path) -> Result<Journal> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let db = Connection::open(path).with_context(|| format!("opening journal {}", path.display()))?;
        // Several `hobsmith run`s may share the journal.
        db.busy_timeout(std::time::Duration::from_secs(30))?;
        // It stays so in the file. Setting it does not wait for another that has the journal open, so it is asked first.
        let mode = || db.query_row("PRAGMA journal_mode", [], |r| r.get::<_, String>(0));
        for tries in 0.. {
            if mode()? == "wal" {
                break;
            }
            match db.pragma_update(None, "journal_mode", "WAL") {
                Err(e) if tries >= 300 => return Err(e.into()),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(100)),
                Ok(()) => {}
            }
        }
        let j = Journal { db, events: path.parent().map(|d| d.join(crate::events::FILE)) };
        j.migrate()?;
        Ok(j)
    }

    /// Begin to write. A transaction that only reads at first is refused at once, without waiting, when another wrote
    /// meanwhile; one that is to write from the start waits its turn.
    fn write(&self) -> rusqlite::Result<rusqlite::Transaction<'_>> {
        rusqlite::Transaction::new_unchecked(&self.db, rusqlite::TransactionBehavior::Immediate)
    }

    pub fn in_memory() -> Result<Journal> {
        let j = Journal { db: Connection::open_in_memory()?, events: None };
        j.migrate()?;
        Ok(j)
    }

    fn migrate(&self) -> Result<()> {
        let version = || self.db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0));
        if version()? == SCHEMA_VERSION {
            return Ok(());
        }
        // One process at a time, all of it or nothing: another may open the same journal at this moment.
        self.db.execute_batch("BEGIN IMMEDIATE")?;
        let done = version().map_err(Into::into).and_then(|v| self.migrate_from(v));
        self.db.execute_batch(if done.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
        done
    }

    fn migrate_from(&self, v: i64) -> Result<()> {
        if v > SCHEMA_VERSION {
            anyhow::bail!("journal schema {v} is newer than this Hobsmith supports ({SCHEMA_VERSION})");
        }
        if v < 1 {
            self.db.execute_batch(
                "CREATE TABLE attempt (
                    id INTEGER PRIMARY KEY, item TEXT NOT NULL, step TEXT NOT NULL, number INTEGER NOT NULL,
                    profile TEXT NOT NULL, ecosystem TEXT NOT NULL, model TEXT NOT NULL,
                    agent_version TEXT, prompt_version TEXT NOT NULL, base_commit TEXT NOT NULL,
                    result_commit TEXT, started TEXT NOT NULL DEFAULT (datetime('now')), ended TEXT,
                    exit_class TEXT, result_status TEXT, log_path TEXT,
                    UNIQUE(item, step, number));
                 CREATE TABLE verdict (
                    id INTEGER PRIMARY KEY, attempt INTEGER REFERENCES attempt(id), item TEXT NOT NULL,
                    check_name TEXT NOT NULL, sort TEXT NOT NULL, verdict TEXT NOT NULL,
                    judged TEXT NOT NULL, evidence TEXT NOT NULL DEFAULT '',
                    at TEXT NOT NULL DEFAULT (datetime('now')));
                 CREATE TABLE usage (
                    id INTEGER PRIMARY KEY, attempt INTEGER NOT NULL REFERENCES attempt(id),
                    unit TEXT NOT NULL, value REAL);
                 PRAGMA user_version = 1;",
            )?;
        }
        if v < 2 {
            self.db.execute_batch(
                "CREATE TABLE reservation (
                    id INTEGER PRIMARY KEY, item TEXT NOT NULL, prefix TEXT NOT NULL,
                    first INTEGER NOT NULL, last INTEGER NOT NULL,
                    at TEXT NOT NULL DEFAULT (datetime('now')));
                 CREATE TABLE answer (
                    id INTEGER PRIMARY KEY, item TEXT NOT NULL, role TEXT NOT NULL,
                    question TEXT NOT NULL, answer TEXT NOT NULL, needs_owner INTEGER NOT NULL,
                    at TEXT NOT NULL DEFAULT (datetime('now')));
                 PRAGMA user_version = 2;",
            )?;
        }
        if v < 3 {
            // What each visit of an agent node used, and the verdict it led to (ADR-SMT-029).
            self.db.execute_batch(
                "CREATE TABLE content (
                    id INTEGER PRIMARY KEY, item TEXT NOT NULL, kind TEXT NOT NULL, node TEXT NOT NULL,
                    visit INTEGER NOT NULL, variant TEXT NOT NULL, template TEXT NOT NULL,
                    fragments TEXT NOT NULL, skills TEXT NOT NULL, outputs TEXT NOT NULL,
                    brief_hash TEXT NOT NULL, verdict TEXT,
                    at TEXT NOT NULL DEFAULT (datetime('now')));
                 PRAGMA user_version = 3;",
            )?;
        }
        if v < 4 {
            // What plugins brought in and did (ADR-SMT-048).
            self.db.execute_batch(
                "CREATE TABLE incoming (
                    id INTEGER PRIMARY KEY, source TEXT NOT NULL, key TEXT NOT NULL, title TEXT NOT NULL,
                    payload TEXT NOT NULL, task TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'new',
                    at TEXT NOT NULL DEFAULT (datetime('now')), UNIQUE(source, key));
                 CREATE TABLE plugin_state (source TEXT PRIMARY KEY, state TEXT NOT NULL);
                 CREATE TABLE deed (
                    id INTEGER PRIMARY KEY, task TEXT NOT NULL, action TEXT NOT NULL, input TEXT NOT NULL,
                    status TEXT NOT NULL, answered_by TEXT, note TEXT NOT NULL DEFAULT '',
                    at TEXT NOT NULL DEFAULT (datetime('now')));
                 PRAGMA user_version = 4;",
            )?;
        }
        Ok(())
    }

    /// What an event's program asked to be given again the next time.
    pub fn plugin_state(&self, source: &str) -> Result<serde_json::Value> {
        let s: Option<String> = self.db.query_row("SELECT state FROM plugin_state WHERE source = ?1", [source], |r| r.get(0)).optional()?;
        Ok(s.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::Value::Null))
    }

    /// Take events in that were not there before (`key`, title, the whole event), with the program's state, both
    /// or neither. Returns how many are new.
    pub fn take_events(&self, source: &str, task: &str, events: &[(String, String, serde_json::Value)], state: Option<&serde_json::Value>) -> Result<usize> {
        let tx = self.write()?;
        let mut n = 0;
        for (key, title, payload) in events {
            n += tx.execute("INSERT OR IGNORE INTO incoming (source, key, title, payload, task) VALUES (?1, ?2, ?3, ?4, ?5)", params![source, key, title, payload.to_string(), task])?;
        }
        if let Some(s) = state {
            tx.execute("INSERT INTO plugin_state (source, state) VALUES (?1, ?2) ON CONFLICT(source) DO UPDATE SET state = ?2", params![source, s.to_string()])?;
        }
        tx.commit()?;
        Ok(n)
    }

    /// The oldest events whose task has not begun.
    pub fn new_events(&self, most: usize) -> Result<Vec<Incoming>> {
        let mut st = self.db.prepare("SELECT id, source, key, title, payload, task FROM incoming WHERE status = 'new' ORDER BY id LIMIT ?1")?;
        let rows = st.query_map([most as i64], |r| {
            Ok(Incoming { id: r.get(0)?, source: r.get(1)?, key: r.get(2)?, title: r.get(3)?, payload: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(), task: r.get(5)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn some_events(&self, sql: &str, p: impl rusqlite::Params) -> Result<Vec<Incoming>> {
        let mut st = self.db.prepare(&format!("SELECT id, source, key, title, payload, task FROM incoming WHERE {sql} ORDER BY id"))?;
        let rows = st.query_map(p, |r| Ok(Incoming { id: r.get(0)?, source: r.get(1)?, key: r.get(2)?, title: r.get(3)?, payload: serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or_default(), task: r.get(5)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The messages of a source that belong to one conversation, the oldest first.
    pub fn conversation(&self, source: &str, conversation: &str) -> Result<Vec<Incoming>> {
        self.some_events("source = ?1 AND json_extract(payload, '$.conversation') = ?2", params![source, conversation])
    }

    /// Every message of every channel.
    pub fn messages(&self) -> Result<Vec<Incoming>> {
        self.some_events("source LIKE '%/message'", [])
    }

    /// What was answered in a conversation: the event whose task did it, and the text.
    pub fn replies(&self, action: &str, conversation: &str) -> Result<Vec<(i64, String)>> {
        let mut st = self.db.prepare("SELECT task, json_extract(input, '$.text') FROM deed WHERE action = ?1 AND status = 'done' AND json_extract(input, '$.conversation') = ?2 ORDER BY id")?;
        let rows = st.query_map(params![action, conversation], |r| Ok((r.get::<_, String>(0)?.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(0), r.get::<_, Option<String>>(1)?.unwrap_or_default())))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Where an event is: `started`, `done` or `failed`.
    pub fn end_event(&self, id: i64, status: &str) -> Result<()> {
        self.db.execute("UPDATE incoming SET status = ?2 WHERE id = ?1", params![id, status])?;
        Ok(())
    }

    /// How many events of each source there are, by status.
    pub fn event_counts(&self) -> Result<Vec<(String, String, i64)>> {
        let mut st = self.db.prepare("SELECT source, status, count(*) FROM incoming GROUP BY source, status ORDER BY source, status")?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Note an action that a task wants done; with `ask`, a person has to allow it.
    pub fn add_deed(&self, task: &str, action: &str, input: &serde_json::Value, ask: bool) -> Result<i64> {
        self.db.execute("INSERT INTO deed (task, action, input, status) VALUES (?1, ?2, ?3, ?4)", params![task, action, input.to_string(), if ask { "waiting" } else { "allowed" }])?;
        Ok(self.db.last_insert_rowid())
    }

    pub fn deed(&self, id: i64) -> Result<Option<Deed>> {
        Ok(self.db.query_row("SELECT id, task, action, input, status, answered_by, note, at FROM deed WHERE id = ?1", [id], row_deed).optional()?)
    }

    pub fn waiting_deeds(&self) -> Result<Vec<Deed>> {
        let mut st = self.db.prepare("SELECT id, task, action, input, status, answered_by, note, at FROM deed WHERE status = 'waiting' ORDER BY id")?;
        let rows = st.query_map([], row_deed)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_deed(&self, id: i64, status: &str, by: Option<&str>, note: Option<&str>) -> Result<()> {
        self.db.execute("UPDATE deed SET status = ?2, answered_by = COALESCE(?3, answered_by), note = COALESCE(?4, note) WHERE id = ?1", params![id, status, by, note])?;
        Ok(())
    }

    /// A person's answer. False when it waits for none any more.
    pub fn answer_deed(&self, id: i64, allow: bool, by: &str, why: &str) -> Result<bool> {
        let n = self.db.execute("UPDATE deed SET status = ?2, answered_by = ?3, note = ?4 WHERE id = ?1 AND status = 'waiting'", params![id, if allow { "allowed" } else { "refused" }, by, why])?;
        Ok(n == 1)
    }

    /// Record what a visit of an agent node used; its verdict follows with `content_verdict`.
    pub fn record_content(&self, c: &Content) -> Result<i64> {
        self.db.execute(
            "INSERT INTO content (item, kind, node, visit, variant, template, fragments, skills, outputs, brief_hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![c.item, c.kind, c.node, c.visit, c.variant, c.template, c.fragments.join(","), c.skills.join(","), c.outputs.join(","), c.brief_hash],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    /// What the attempts of the last `days` used, or of all, by profile, model and kind of work (REQ-SMT-039). What an agent did not
    /// report is counted as unknown.
    pub fn used(&self, days: Option<u32>) -> Result<Vec<Used>> {
        let mut st = self.db.prepare(
            "WITH a AS (SELECT id, profile, model, coalesce((SELECT kind FROM content c WHERE c.item = attempt.item LIMIT 1), 'planning and tasks') kind,
                    coalesce(exit_class, '') NOT IN ('finished', 'blocked', 'asked') broke, (julianday(ended) - julianday(started)) * 86400 secs
                 FROM attempt WHERE ended IS NOT NULL AND (?1 IS NULL OR started >= datetime('now', '-' || ?1 || ' days'))),
             u AS (SELECT attempt, sum(CASE WHEN unit IN ('input_tokens', 'output_tokens', 'cache_write_tokens') THEN value END) tokens, sum(CASE WHEN unit = 'cost_usd_estimate' THEN value END) cost FROM usage GROUP BY attempt)
             SELECT profile, model, kind, count(*), sum(broke), sum(secs), sum(tokens), sum(tokens IS NULL), sum(cost), sum(cost IS NULL), sum(CASE WHEN broke THEN cost END), sum(CASE WHEN broke THEN secs ELSE 0 END)
             FROM a LEFT JOIN u ON u.attempt = a.id GROUP BY profile, model, kind ORDER BY profile, model, kind",
        )?;
        let rows = st.query_map(params![days], |r| {
            Ok(Used {
                profile: r.get(0)?, model: r.get(1)?, kind: r.get(2)?, attempts: r.get(3)?, broke_off: r.get(4)?, seconds: r.get(5)?, tokens: r.get(6)?, tokens_unknown: r.get(7)?, cost_usd: r.get(8)?, cost_unknown: r.get(9)?,
                broke_off_cost_usd: r.get(10)?, broke_off_seconds: r.get(11)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Every brief that was given, in order (`hobsmith skills`).
    pub fn briefs(&self) -> Result<Vec<crate::worth::Given>> {
        let mut st = self.db.prepare("SELECT item, kind, node, variant, skills, coalesce(verdict, ''), at FROM content ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok(crate::worth::Given { item: r.get(0)?, kind: r.get(1)?, node: r.get(2)?, variant: r.get(3)?, skills: r.get::<_, String>(4)?.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect(), verdict: r.get(5)?, at: r.get(6)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn content_verdict(&self, id: i64, verdict: &str) -> Result<()> {
        self.db.execute("UPDATE content SET verdict = ?2 WHERE id = ?1", params![id, verdict])?;
        Ok(())
    }

    /// Per kind, node and variant: visits, and how many led to each verdict.
    pub fn content_counts(&self) -> Result<Vec<ContentCount>> {
        let mut st = self.db.prepare("SELECT kind, node, variant, coalesce(verdict, '(none)'), count(*) FROM content GROUP BY kind, node, variant, verdict ORDER BY kind, node, variant")?;
        let rows: Vec<(String, String, String, String, i64)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<rusqlite::Result<_>>()?;
        let mut out: Vec<ContentCount> = Vec::new();
        for (k, n, v, verdict, c) in rows {
            match out.last_mut() {
                Some(last) if last.0 == k && last.1 == n && last.2 == v => {
                    last.3 += c;
                    last.4.push((verdict, c));
                }
                _ => out.push((k, n, v, c, vec![(verdict, c)])),
            }
        }
        Ok(out)
    }

    /// Start a new attempt of a step of a work item, numbered after the earlier ones.
    /// Append an event to the product's stream (ADR-SMT-030). A stream that cannot be written
    /// never stops the work: the journal stays the record.
    pub fn event(&self, kind: &str, item: Option<&str>, fields: serde_json::Value) {
        if let Some(p) = &self.events
            && let Err(e) = crate::events::append(p, kind, item, fields)
        {
            eprintln!("hobsmith: could not write the event stream: {e:#}");
        }
    }

    /// The path of the event stream, if the journal has one.
    pub fn events_path(&self) -> Option<&Path> {
        self.events.as_deref()
    }

    pub fn start_attempt(&self, a: &NewAttempt) -> Result<Attempt> {
        let number: i64 = self.db.query_row(
            "SELECT COALESCE(MAX(number), 0) + 1 FROM attempt WHERE item = ?1 AND step = ?2",
            params![a.item, a.step],
            |r| r.get(0),
        )?;
        self.db.execute(
            "INSERT INTO attempt (item, step, number, profile, ecosystem, model, prompt_version, base_commit)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![a.item, a.step, number, a.profile, a.ecosystem, a.model, a.prompt_version, a.base_commit],
        )?;
        let at = self.attempt(self.db.last_insert_rowid())?;
        self.event("attempt_start", Some(&a.item), serde_json::json!({"attempt": number, "attempt_id": at.id, "role": a.step, "profile": a.profile, "ecosystem": a.ecosystem, "model": a.model, "prompt": a.prompt_version}));
        Ok(at)
    }

    /// Record how an attempt ended.
    pub fn end_attempt(&self, id: i64, exit_class: &str, result_status: Option<&str>, result_commit: Option<&str>, agent_version: Option<&str>, log_path: Option<&str>) -> Result<()> {
        self.db.execute(
            "UPDATE attempt SET ended = datetime('now'), exit_class = ?2, result_status = ?3, result_commit = ?4,
             agent_version = COALESCE(?5, agent_version), log_path = COALESCE(?6, log_path) WHERE id = ?1",
            params![id, exit_class, result_status, result_commit, agent_version, log_path],
        )?;
        if self.events.is_some() {
            let a = self.attempt(id)?;
            let mut usage = serde_json::Map::new();
            let mut st = self.db.prepare("SELECT unit, sum(value) FROM usage WHERE attempt = ?1 GROUP BY unit")?;
            for r in st.query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<f64>>(1)?)))? {
                let (u, v) = r?;
                usage.insert(u, serde_json::json!(v));
            }
            let cost = usage.remove("cost_usd_estimate");
            let duration = usage.remove("duration_ms");
            self.event(
                "attempt_end",
                Some(&a.item),
                serde_json::json!({"attempt": a.number, "attempt_id": id, "role": a.step, "profile": a.profile, "exit": exit_class, "status": result_status, "commit": result_commit, "log": log_path, "tokens": usage, "cost_usd": cost, "duration_ms": duration}),
            );
        }
        Ok(())
    }

    pub fn attempt(&self, id: i64) -> Result<Attempt> {
        Ok(self.db.query_row(
            "SELECT id, item, step, number, profile, exit_class, result_status, result_commit FROM attempt WHERE id = ?1",
            [id],
            row_attempt,
        )?)
    }

    pub fn attempts(&self, item: &str, step: &str) -> Result<Vec<Attempt>> {
        let mut st = self.db.prepare(
            "SELECT id, item, step, number, profile, exit_class, result_status, result_commit FROM attempt
             WHERE item = ?1 AND step = ?2 ORDER BY number",
        )?;
        let rows = st.query_map(params![item, step], row_attempt)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// An attempt that started and never ended: a run that was interrupted.
    pub fn unfinished(&self, item: &str) -> Result<Option<Attempt>> {
        Ok(self
            .db
            .query_row(
                "SELECT id, item, step, number, profile, exit_class, result_status, result_commit FROM attempt
                 WHERE item = ?1 AND ended IS NULL ORDER BY id DESC LIMIT 1",
                [item],
                row_attempt,
            )
            .optional()?)
    }

    /// Close every attempt still open, as interrupted. Only for the one Hobsmith process that holds
    /// the product's lock: no attempt can then be running (ADR-SMT-022). Returns how many it closed.
    pub fn close_unfinished(&self) -> Result<usize> {
        Ok(self.db.execute("UPDATE attempt SET ended = datetime('now'), exit_class = 'infra_error' WHERE ended IS NULL", [])?)
    }

    /// Every usable review verdict (ADR-SMT-025): item, verdict, the commit it judged.
    pub fn reviews(&self) -> Result<Vec<(String, String, String)>> {
        let mut st = self.db.prepare("SELECT item, verdict, judged FROM verdict WHERE check_name = 'review' AND verdict IN ('pass', 'revise', 'owner') ORDER BY id")?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The findings of the item's latest usable review.
    pub fn last_findings(&self, item: &str) -> Result<Vec<serde_json::Value>> {
        let text: Option<String> = self
            .db
            .query_row("SELECT evidence FROM verdict WHERE item = ?1 AND check_name = 'review' AND verdict <> 'error' ORDER BY id DESC LIMIT 1", [item], |r| r.get(0))
            .optional()?;
        Ok(text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default())
    }

    /// The items whose authors ran longest or out of time, latest first: item, author attempts,
    /// attempts that reached the time limit, minutes in all. For the planner, to size new items.
    pub fn sizes(&self, most: u32) -> Result<Vec<(String, u32, u32, u32)>> {
        let mut st = self.db.prepare(
            "SELECT item, count(*), sum(exit_class = 'limit_reached'), CAST(sum(strftime('%s', ended) - strftime('%s', started)) / 60 AS INTEGER)
             FROM attempt WHERE ended IS NOT NULL AND exit_class <> 'infra_error' AND item NOT LIKE 'task-%' AND step NOT LIKE 'ask-%' AND step <> 'sources' AND step NOT IN ('plan', 'scout', 'reviewer', 'arbiter', 'planner')
             GROUP BY item ORDER BY max(id) DESC LIMIT ?1",
        )?;
        let rows = st.query_map([most], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// What an item has spent since a time, in the journal's `YYYY-MM-DD HH:MM:SS` UTC form: the attempts of its
    /// authors, and the seconds of these and of those who judged them. Answers from roles, comparisons with sources
    /// and attempts cut short by the machine (`infra_error`) use nothing of it.
    pub fn spent(&self, item: &str, since: Option<&str>) -> Result<(u32, u64)> {
        Ok(self.db.query_row(
            "SELECT COALESCE(sum(step NOT IN ('reviewer', 'arbiter', 'planner')), 0), COALESCE(sum(strftime('%s', COALESCE(ended, datetime('now'))) - strftime('%s', started)), 0)
             FROM attempt WHERE item = ?1 AND step NOT LIKE 'ask-%' AND step <> 'sources' AND COALESCE(exit_class, '') <> 'infra_error' AND started >= ?2",
            params![item, since.unwrap_or("0000")],
            |r| Ok((r.get::<_, i64>(0)? as u32, r.get::<_, i64>(1)?.max(0) as u64)),
        )?)
    }

    /// How many blocking findings each review of the item had since a time, the earliest first.
    pub fn blocking(&self, item: &str, since: Option<&str>) -> Result<Vec<usize>> {
        let mut st = self.db.prepare("SELECT evidence FROM verdict WHERE item = ?1 AND check_name = 'review' AND verdict IN ('pass', 'revise', 'owner') AND at >= ?2 ORDER BY id")?;
        let rows = st.query_map(params![item, since.unwrap_or("0000")], |r| r.get::<_, String>(0))?;
        let count = |t: String| serde_json::from_str::<Vec<serde_json::Value>>(&t).unwrap_or_default().iter().filter(|f| f["severity"] == "blocking").count();
        Ok(rows.map(|r| r.map(count)).collect::<rusqlite::Result<_>>()?)
    }

    pub fn record_usage(&self, attempt: i64, usage: &[Usage]) -> Result<()> {
        for u in usage {
            self.db.execute("INSERT INTO usage (attempt, unit, value) VALUES (?1, ?2, ?3)", params![attempt, u.unit, u.value])?;
        }
        Ok(())
    }

    pub fn usage(&self, attempt: i64) -> Result<Vec<Usage>> {
        let mut st = self.db.prepare("SELECT unit, value FROM usage WHERE attempt = ?1 ORDER BY id")?;
        let rows = st.query_map([attempt], |r| Ok(Usage { unit: r.get(0)?, value: r.get(1)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Record a verdict. `judged` identifies exactly what was judged (commits and model revision);
    /// a verdict counts only while that is still what the item stands on (ADR-SMT-012).
    pub fn record_verdict(&self, attempt: Option<i64>, v: &Verdict) -> Result<()> {
        self.db.execute(
            "INSERT INTO verdict (attempt, item, check_name, sort, verdict, judged, evidence) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![attempt, v.item, v.check, v.sort, v.verdict, v.judged, v.evidence],
        )?;
        if self.events.is_some() {
            if v.check == "review" {
                let findings: Vec<serde_json::Value> = serde_json::from_str(&v.evidence).unwrap_or_default();
                let mut by = std::collections::BTreeMap::<String, u64>::new();
                for f in &findings {
                    *by.entry(f.get("severity").and_then(|s| s.as_str()).unwrap_or("finding").to_string()).or_default() += 1;
                }
                let error = (v.verdict == "error").then(|| v.evidence.clone());
                self.event("review", Some(&v.item), serde_json::json!({"verdict": v.verdict, "findings": by, "judged": v.judged, "error": error}));
            } else {
                self.event("check", Some(&v.item), serde_json::json!({"check": v.check, "sort": v.sort, "verdict": v.verdict, "judged": v.judged}));
            }
        }
        Ok(())
    }

    /// The latest verdict of `check` on `item` for exactly `judged`, if any.
    /// What agents judged and found: the row, the item, the commit and the findings, oldest first.
    pub fn judged(&self) -> Result<Vec<(i64, String, String, String)>> {
        let mut st = self.db.prepare("SELECT id, item, judged, evidence FROM verdict WHERE sort = 'agent' AND evidence LIKE '[%' ORDER BY id")?;
        Ok(st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<rusqlite::Result<_>>()?)
    }

    pub fn verdict_for(&self, item: &str, check: &str, judged: &str) -> Result<Option<Verdict>> {
        Ok(self
            .db
            .query_row(
                "SELECT item, check_name, sort, verdict, judged, evidence FROM verdict
                 WHERE item = ?1 AND check_name = ?2 AND judged = ?3 ORDER BY id DESC LIMIT 1",
                params![item, check, judged],
                |r| Ok(Verdict { item: r.get(0)?, check: r.get(1)?, sort: r.get(2)?, verdict: r.get(3)?, judged: r.get(4)?, evidence: r.get(5)? }),
            )
            .optional()?)
    }
}

/// A block of element ids reserved for one item (ADR-SMT-021).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Reservation {
    pub prefix: String,
    pub first: u64,
    pub last: u64,
}

/// A role's answer to an item's question (ADR-SMT-021).
/// Kind, node, variant, visits, and the visits per verdict.
pub type ContentCount = (String, String, String, i64, Vec<(String, i64)>);

/// What a visit of an agent node used (ADR-SMT-029).
#[derive(Debug, Clone, Default)]
pub struct Content {
    pub item: String,
    pub kind: String,
    pub node: String,
    pub visit: u32,
    pub variant: String,
    pub template: String,
    pub fragments: Vec<String>,
    pub skills: Vec<String>,
    pub outputs: Vec<String>,
    pub brief_hash: String,
}

/// What the attempts of one profile on one kind of work used. A sum is none when no agent reported it.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Used {
    pub profile: String,
    pub model: String,
    pub kind: String,
    pub attempts: i64,
    /// Attempts that did not finish: out of time, or broken off.
    pub broke_off: i64,
    pub seconds: f64,
    /// Read and written, without what came from a cache.
    pub tokens: Option<f64>,
    pub tokens_unknown: i64,
    pub cost_usd: Option<f64>,
    pub cost_unknown: i64,
    pub broke_off_cost_usd: Option<f64>,
    pub broke_off_seconds: f64,
}

impl Used {
    pub fn add(&mut self, o: &Used) {
        let plus = |a: Option<f64>, b: Option<f64>| if a.is_none() && b.is_none() { None } else { Some(a.unwrap_or(0.0) + b.unwrap_or(0.0)) };
        self.attempts += o.attempts;
        self.broke_off += o.broke_off;
        self.seconds += o.seconds;
        self.tokens = plus(self.tokens, o.tokens);
        self.tokens_unknown += o.tokens_unknown;
        self.cost_usd = plus(self.cost_usd, o.cost_usd);
        self.cost_unknown += o.cost_unknown;
        self.broke_off_cost_usd = plus(self.broke_off_cost_usd, o.broke_off_cost_usd);
        self.broke_off_seconds += o.broke_off_seconds;
    }

    /// In words; what is not known is said, and is no zero.
    pub fn words(&self) -> String {
        let time = |s: f64| if s >= 3600.0 { format!("{:.1} h", s / 3600.0) } else { format!("{:.0} min", s / 60.0) };
        let but = |n: i64| if n > 0 { format!(" and {n} unknown") } else { String::new() };
        let tokens = self.tokens.map_or("tokens unknown".to_string(), |t| format!("{} tokens{}", if t >= 1e6 { format!("{:.1} M", t / 1e6) } else { format!("{:.0} k", t / 1e3) }, but(self.tokens_unknown)));
        let cost = self.cost_usd.map_or("cost unknown".to_string(), |c| format!("${c:.2}{}", but(self.cost_unknown)));
        let broke = if self.broke_off > 0 { format!("; {} did not finish: {}{}", self.broke_off, time(self.broke_off_seconds), self.broke_off_cost_usd.map(|c| format!(", ${c:.2}")).unwrap_or_default()) } else { String::new() };
        format!("{} attempt(s), {}, {tokens}, {cost}{broke}", self.attempts, time(self.seconds))
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Answer {
    pub role: String,
    pub question: String,
    pub answer: String,
    pub needs_owner: bool,
}

impl Journal {
    /// Reserve `count` ids of `prefix` for `item`, above `highest_in_use` and above every block
    /// ever reserved, so that ids are never handed out twice. One transaction, so parallel runs
    /// sharing the journal get disjoint blocks.
    pub fn reserve(&self, item: &str, prefix: &str, highest_in_use: u64, count: u64) -> Result<Reservation> {
        let tx = self.write()?;
        let reserved: Option<i64> = tx.query_row("SELECT MAX(last) FROM reservation WHERE prefix = ?1", [prefix], |r| r.get(0))?;
        let first = highest_in_use.max(reserved.unwrap_or(0) as u64) + 1;
        let last = first + count - 1;
        tx.execute("INSERT INTO reservation (item, prefix, first, last) VALUES (?1, ?2, ?3, ?4)", params![item, prefix, first as i64, last as i64])?;
        tx.commit()?;
        Ok(Reservation { prefix: prefix.into(), first, last })
    }

    /// The latest block of each prefix reserved for `item`.
    /// Every block the item holds, for each prefix. A run that starts again reserves a new block
    /// (`reserve` allocates after all others), and the ids the earlier runs created stay the item's.
    pub fn reservations(&self, item: &str) -> Result<Vec<Reservation>> {
        let mut st = self.db.prepare("SELECT prefix, first, last FROM reservation WHERE item = ?1 ORDER BY prefix, id")?;
        let rows = st.query_map([item], |r| Ok(Reservation { prefix: r.get(0)?, first: r.get::<_, i64>(1)? as u64, last: r.get::<_, i64>(2)? as u64 }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn record_answer(&self, item: &str, a: &Answer) -> Result<()> {
        self.db.execute(
            "INSERT INTO answer (item, role, question, answer, needs_owner) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![item, a.role, a.question, a.answer, a.needs_owner as i64],
        )?;
        Ok(())
    }

    pub fn answers(&self, item: &str) -> Result<Vec<Answer>> {
        let mut st = self.db.prepare("SELECT role, question, answer, needs_owner FROM answer WHERE item = ?1 ORDER BY id")?;
        let rows = st.query_map([item], |r| Ok(Answer { role: r.get(0)?, question: r.get(1)?, answer: r.get(2)?, needs_owner: r.get::<_, i64>(3)? != 0 }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Attempts started and not ended, other than those of `item`: what is in flight now.
    pub fn in_flight(&self, except_item: &str) -> Result<Vec<Attempt>> {
        let mut st = self.db.prepare(
            "SELECT id, item, step, number, profile, exit_class, result_status, result_commit FROM attempt
             WHERE ended IS NULL AND item <> ?1 AND started > datetime('now', '-1 day') ORDER BY id",
        )?;
        let rows = st.query_map([except_item], row_attempt)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn row_attempt(r: &rusqlite::Row) -> rusqlite::Result<Attempt> {
    Ok(Attempt {
        id: r.get(0)?,
        item: r.get(1)?,
        step: r.get(2)?,
        number: r.get(3)?,
        profile: r.get(4)?,
        exit_class: r.get(5)?,
        result_status: r.get(6)?,
        result_commit: r.get(7)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_used_is_summed_and_what_is_unknown_is_no_zero() {
        let d = tempfile::tempdir().unwrap();
        let j = Journal::open(&d.path().join("j.sqlite")).unwrap();
        let one = |item: &str, profile: &str, exit: &str, usage: &[(&str, Option<f64>)]| {
            let a = j.start_attempt(&NewAttempt { item: item.into(), step: format!("{profile}-{exit}"), profile: profile.into(), ecosystem: "e".into(), model: "m".into(), prompt_version: "t".into(), base_commit: "b".into() }).unwrap();
            j.record_usage(a.id, &usage.iter().map(|(u, v)| Usage { unit: (*u).into(), value: *v }).collect::<Vec<_>>()).unwrap();
            j.end_attempt(a.id, exit, None, None, None, None).unwrap();
        };
        j.record_content(&Content { item: "PI-1".into(), kind: "code".into(), node: "author".into(), visit: 1, variant: "default".into(), template: "t".into(), fragments: vec![], skills: vec![], outputs: vec![], brief_hash: String::new() }).unwrap();
        one("PI-1", "author", "finished", &[("input_tokens", Some(1000.0)), ("output_tokens", Some(500.0)), ("cache_read_tokens", Some(9000.0)), ("cost_usd_estimate", Some(0.5))]);
        one("PI-1", "author", "limit_reached", &[("input_tokens", None), ("cost_usd_estimate", Some(0.25))]);
        one("PI-2", "quiet", "finished", &[]);
        let u = j.used(None).unwrap();
        assert_eq!(u.len(), 2);
        assert_eq!((u[0].kind.as_str(), u[0].attempts, u[0].broke_off, u[0].tokens, u[0].tokens_unknown, u[0].cost_usd, u[0].broke_off_cost_usd), ("code", 2, 1, Some(1500.0), 1, Some(0.75), Some(0.25)));
        assert_eq!((u[1].kind.as_str(), u[1].tokens, u[1].cost_usd), ("planning and tasks", None, None));
        assert!(u[1].words().contains("tokens unknown, cost unknown") && u[0].words().contains("2 k tokens and 1 unknown, $0.75; 1 did not finish"), "{} / {}", u[0].words(), u[1].words());
        assert_eq!(j.used(Some(1)).unwrap().len(), 2);
    }

    fn new(item: &str) -> NewAttempt {
        NewAttempt { item: item.into(), step: "author".into(), profile: "p".into(), ecosystem: "e".into(), model: "m".into(), prompt_version: "t1".into(), base_commit: "abc".into() }
    }

    #[test]
    fn a_budget_counts_the_attempts_of_authors_and_reviews_tell_what_they_found() {
        let d = tempfile::tempdir().unwrap();
        let j = Journal::open(&d.path().join("j.sqlite")).unwrap();
        for step in ["author", "sources", "sources", "reviewer", "author", "ask-owner", "planner"] {
            let a = j.start_attempt(&NewAttempt { step: step.into(), ..new("PI-1") }).unwrap();
            j.end_attempt(a.id, "finished", None, None, None, None).unwrap();
        }
        assert_eq!(j.spent("PI-1", None).unwrap().0, 2);
        assert_eq!(j.spent("PI-2", None).unwrap(), (0, 0));
        for (verdict, found) in [("revise", r#"[{"severity": "blocking"}, {"severity": "minor"}, {"severity": "blocking"}]"#), ("covered", "[]"), ("error", "no verdict"), ("revise", r#"[{"severity": "blocking"}]"#)] {
            j.record_verdict(None, &Verdict { item: "PI-1".into(), check: "review".into(), sort: "agent".into(), verdict: verdict.into(), judged: "c".into(), evidence: found.into() }).unwrap();
        }
        assert_eq!(j.blocking("PI-1", None).unwrap(), [2, 1]);
    }

    #[test]
    fn many_at_once_wait_for_each_other() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("journal.sqlite");
        let all: Vec<u64> = std::thread::scope(|s| {
            let runs: Vec<_> = (0..6)
                .map(|n| {
                    let path = &path;
                    s.spawn(move || (0..60).map(|_| Journal::open(path).unwrap().reserve(&format!("I{n}"), "PI-X", 0, 1).unwrap().first).collect::<Vec<_>>())
                })
                .collect();
            runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
        });
        let distinct: std::collections::BTreeSet<u64> = all.iter().copied().collect();
        assert_eq!((all.len(), distinct.len()), (360, 360), "no id twice, and none refused");
    }

    #[test]
    fn attempts_are_numbered_per_item_and_step() {
        let j = Journal::in_memory().unwrap();
        assert_eq!(j.start_attempt(&new("A")).unwrap().number, 1);
        assert_eq!(j.start_attempt(&new("A")).unwrap().number, 2);
        assert_eq!(j.start_attempt(&new("B")).unwrap().number, 1);
        assert_eq!(j.attempts("A", "author").unwrap().len(), 2);
    }

    #[test]
    fn unfinished_attempt_is_found_until_ended() {
        let j = Journal::in_memory().unwrap();
        let a = j.start_attempt(&new("A")).unwrap();
        assert_eq!(j.unfinished("A").unwrap().unwrap().id, a.id);
        j.end_attempt(a.id, "finished", Some("finished"), Some("def"), Some("1.0"), None).unwrap();
        assert!(j.unfinished("A").unwrap().is_none());
        assert_eq!(j.attempt(a.id).unwrap().exit_class.as_deref(), Some("finished"));
    }

    #[test]
    fn unreported_usage_is_unknown_not_zero() {
        let j = Journal::in_memory().unwrap();
        let a = j.start_attempt(&new("A")).unwrap();
        j.record_usage(a.id, &[Usage { unit: "input_tokens".into(), value: Some(100.0) }, Usage { unit: "cost_usd".into(), value: None }]).unwrap();
        let u = j.usage(a.id).unwrap();
        assert_eq!(u[1].value, None);
        assert_eq!(u[0].value, Some(100.0));
    }

    #[test]
    fn verdict_counts_only_for_what_it_judged() {
        let j = Journal::in_memory().unwrap();
        let v = Verdict { item: "A".into(), check: "model-valid".into(), sort: "command".into(), verdict: "pass".into(), judged: "c1".into(), evidence: String::new() };
        j.record_verdict(None, &v).unwrap();
        assert!(j.verdict_for("A", "model-valid", "c1").unwrap().is_some());
        assert!(j.verdict_for("A", "model-valid", "c2").unwrap().is_none());
    }

    #[test]
    fn reservations_never_overlap_and_answers_are_kept() {
        let j = Journal::in_memory().unwrap();
        let a = j.reserve("A", "ADR-EX", 9, 10).unwrap();
        let b = j.reserve("B", "ADR-EX", 9, 10).unwrap();
        assert_eq!((a.first, a.last, b.first, b.last), (10, 19, 20, 29));
        let c = j.reserve("C", "ADR-EX", 40, 5).unwrap();
        assert_eq!(c.first, 41);
        assert_eq!(j.reservations("B").unwrap(), vec![b]);
        // A second block of the same item is kept with the first: the ids an earlier run created.
        let a2 = j.reserve("A", "ADR-EX", 40, 3).unwrap();
        assert_eq!(j.reservations("A").unwrap(), vec![a.clone(), a2]);
        j.record_answer("A", &Answer { role: "architect".into(), question: "q".into(), answer: "a".into(), needs_owner: false }).unwrap();
        assert_eq!(j.answers("A").unwrap()[0].answer, "a");
        let x = j.start_attempt(&new("X")).unwrap();
        assert_eq!(j.in_flight("A").unwrap()[0].id, x.id);
        assert!(j.in_flight("X").unwrap().is_empty());
    }

    #[test]
    fn reopening_keeps_data() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("j.sqlite");
        let id = Journal::open(&p).unwrap().start_attempt(&new("A")).unwrap().id;
        assert_eq!(Journal::open(&p).unwrap().attempt(id).unwrap().item, "A");
    }
}
