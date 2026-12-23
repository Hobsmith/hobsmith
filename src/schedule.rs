//! Work by the clock (ADR-SMT-036): when a schedule starts its task (`task.rs`), by its crontab line. Only a driving process keeps the time; a time that was missed while none ran is
//! made up for once.

use std::collections::BTreeMap;

use anyhow::{Context, Result};

use crate::config::{Config, Schedule};

/// The times a crontab line names: which minutes, hours, days of the month, months and days of the week.
#[derive(Debug, Clone, PartialEq)]
pub struct Cron {
    minutes: Vec<u32>,
    hours: Vec<u32>,
    days: Vec<u32>,
    months: Vec<u32>,
    weekdays: Vec<u32>,
    /// Whether the days of the month, or of the week, are limited: when both are, either will do.
    by_day: bool,
    by_weekday: bool,
}

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

/// One field of a crontab line: `*`, a value, a range `a-b`, each with a step `/n`, or a list of them.
fn field(text: &str, what: &str, low: u32, high: u32, names: &[&str]) -> Result<Vec<u32>, String> {
    let value = |v: &str| -> Result<u32, String> {
        let named = names.iter().position(|n| n.eq_ignore_ascii_case(v)).map(|i| i as u32 + low);
        named.or_else(|| v.parse().ok()).filter(|n| (low..=high).contains(n)).ok_or_else(|| format!("`{v}` is not a {what} ({low} to {high})"))
    };
    let mut out = std::collections::BTreeSet::new();
    for part in text.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((r, s)) => (r, Some(s.parse::<u32>().ok().filter(|s| *s > 0).ok_or_else(|| format!("`{part}`: a step is a number above 0"))?)),
            None => (part, None),
        };
        let (a, b) = match (range, range.split_once('-')) {
            ("*", _) => (low, high),
            (_, Some((a, b))) => (value(a)?, value(b)?),
            // `5/15` runs on from 5.
            _ => (value(range)?, if step.is_some() { high } else { value(range)? }),
        };
        if a > b {
            return Err(format!("`{range}` runs backwards"));
        }
        out.extend((a..=b).step_by(step.unwrap_or(1) as usize));
    }
    Ok(out.into_iter().collect())
}

impl Cron {
    /// Read `minute hour day-of-month month day-of-week`, or `@hourly`, `@daily`, `@weekly`, `@monthly`.
    pub fn parse(line: &str) -> Result<Cron, String> {
        let line = match line.trim() {
            "@hourly" => "0 * * * *",
            "@daily" | "@midnight" => "0 0 * * *",
            "@weekly" => "0 0 * * 0",
            "@monthly" => "0 0 1 * *",
            other => other,
        };
        let f: Vec<&str> = line.split_whitespace().collect();
        let [minute, hour, day, month, weekday] = f.as_slice() else {
            return Err(format!("`{line}` has {} field(s); a crontab line has five: minute hour day-of-month month day-of-week", f.len()));
        };
        let mut weekdays = field(weekday, "day of the week", 0, 7, &DAYS)?;
        // Sunday is 0 and 7.
        if weekdays.contains(&7) {
            weekdays.retain(|d| *d != 7 && *d != 0);
            weekdays.push(0);
        }
        let c = Cron {
            minutes: field(minute, "minute", 0, 59, &[])?,
            hours: field(hour, "hour", 0, 23, &[])?,
            days: field(day, "day of the month", 1, 31, &[])?,
            months: field(month, "month", 1, 12, &MONTHS)?,
            weekdays,
            by_day: !day.starts_with('*'),
            by_weekday: !weekday.starts_with('*'),
        };
        if c.after(crate::lock::epoch_now() as i64).is_none() {
            return Err(format!("`{line}` names a day that never comes"));
        }
        Ok(c)
    }

    fn on(&self, tm: &libc::tm) -> bool {
        let (day, weekday) = (self.days.contains(&(tm.tm_mday as u32)), self.weekdays.contains(&(tm.tm_wday as u32)));
        let either = if self.by_day && self.by_weekday { day || weekday } else { day && weekday };
        either && self.months.contains(&(tm.tm_mon as u32 + 1))
    }

    /// The first of its times after `t`, by the machine's clock.
    pub fn after(&self, t: i64) -> Option<i64> {
        // A day in noon's name, so that a change of the clock never skips or repeats one. 29 February
        // may be eight years away.
        for d in 0..=366 * 8 + 2 {
            // SAFETY: plain conversions between a time and its parts, into our own values.
            let day = unsafe {
                let mut tm: libc::tm = std::mem::zeroed();
                libc::localtime_r(&t, &mut tm);
                tm.tm_mday += d;
                (tm.tm_hour, tm.tm_min, tm.tm_sec, tm.tm_isdst) = (12, 0, 0, -1);
                libc::mktime(&mut tm);
                tm
            };
            if !self.on(&day) {
                continue;
            }
            for h in &self.hours {
                for m in &self.minutes {
                    let mut tm = day;
                    (tm.tm_hour, tm.tm_min, tm.tm_sec, tm.tm_isdst) = (*h as i32, *m as i32, 0, -1);
                    // SAFETY: as above.
                    let at = unsafe { libc::mktime(&mut tm) };
                    if at > t {
                        return Some(at);
                    }
                }
            }
        }
        None
    }
}

/// When a schedule that ran last at `last` runs next.
pub fn next(s: &Schedule, last: i64) -> Option<i64> {
    if let Some(every) = &s.every {
        return Some(last + every);
    }
    Cron::parse(s.cron.as_deref()?).ok()?.after(last)
}

fn path(cfg: &Config) -> std::path::PathBuf {
    cfg.state_dir().join("schedule.json")
}

/// When each schedule ran last (or was first seen).
pub fn last_runs(cfg: &Config) -> BTreeMap<String, i64> {
    std::fs::read(path(cfg)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// The task a schedule starts. That of an event asks what is new; each event then starts the task it names.
pub fn task_of(name: &str, s: &Schedule) -> String {
    if s.event.is_some() {
        return format!("schedule-{name}");
    }
    s.task.clone().unwrap_or_else(|| format!("schedule-{name}"))
}

fn seen_path(cfg: &Config) -> std::path::PathBuf {
    cfg.state_dir().join("merged-seen.json")
}

/// What the product's branch held when each `after_merge` schedule ran last: the commit, and its substance.
fn seen(cfg: &Config) -> BTreeMap<String, (String, String)> {
    std::fs::read(seen_path(cfg)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Note that every `after_merge` schedule has seen the branch as it is at `commit`. What was merged after
/// that, if only a moment later, is still to be seen.
pub fn see(cfg: &Config, commit: &str) -> Result<()> {
    let names: Vec<&String> = cfg.kinds.schedule.iter().filter(|(_, s)| s.after_merge).map(|(n, _)| n).collect();
    see_for(cfg, &names, commit)
}

fn see_for(cfg: &Config, names: &[&String], commit: &str) -> Result<()> {
    if names.is_empty() {
        return Ok(());
    }
    let is = (commit.to_string(), crate::merge::substance_at(cfg, commit)?);
    let mut m = seen(cfg);
    for n in names {
        m.insert((*n).clone(), is.clone());
    }
    std::fs::create_dir_all(cfg.state_dir())?;
    std::fs::write(seen_path(cfg), serde_json::to_vec(&m)?).context("noting what was merged")
}

/// Whether the branch holds something else than when the schedule ran last.
fn merged(cfg: &Config, name: &String) -> bool {
    let Ok(head) = crate::workspace::git(&cfg.root, &["rev-parse", "HEAD"]) else { return false };
    let Some((commit, held)) = seen(cfg).remove(name) else { return true };
    if commit == head {
        return false;
    }
    match crate::merge::substance_at(cfg, &head) {
        Ok(s) if s != held => true,
        // Only bookkeeping changed: do not work that out again.
        _ => {
            let _ = see_for(cfg, &[name], &head);
            false
        }
    }
}

pub fn note(cfg: &Config, name: &str, at: i64) -> Result<()> {
    if cfg.kinds.schedule.get(name).is_some_and(|s| s.after_merge) {
        let head = crate::workspace::git(&cfg.root, &["rev-parse", "HEAD"])?;
        see_for(cfg, &[&name.to_string()], &head)?;
    }
    let mut m = last_runs(cfg);
    m.insert(name.into(), at);
    std::fs::create_dir_all(cfg.state_dir())?;
    let tmp = path(cfg).with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec(&m)?)?;
    std::fs::rename(&tmp, path(cfg)).context("noting a schedule")
}

/// The schedules that are due. One seen for the first time waits for its next time.
pub fn due(cfg: &Config) -> Vec<String> {
    if cfg.kinds.schedule.is_empty() {
        return vec![];
    }
    let now = crate::lock::epoch_now() as i64;
    let last = last_runs(cfg);
    let mut out = Vec::new();
    for (name, s) in &cfg.kinds.schedule {
        match last.get(name) {
            Some(l) if next(s, *l).is_some_and(|t| t <= now) => out.push(name.clone()),
            Some(_) => {}
            // One by the clock waits for its next time; one that follows merges begins with what is there.
            None if s.cron.is_some() => drop(note(cfg, name, now)),
            None if s.every.is_some() => out.push(name.clone()),
            None => {}
        }
        if s.after_merge && !out.contains(name) && merged(cfg, name) {
            out.push(name.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts of a time by the machine's clock: month, day, hour, minute, weekday.
    fn parts(t: i64) -> (i32, i32, i32, i32, i32) {
        // SAFETY: a plain conversion into our own value.
        let tm = unsafe {
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&t, &mut tm);
            tm
        };
        (tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_wday)
    }

    fn times(line: &str, n: usize) -> Vec<i64> {
        let c = Cron::parse(line).unwrap();
        let mut t = 1_797_900_000; // December 2026
        (0..n).map(|_| { t = c.after(t).unwrap(); t }).collect()
    }

    #[test]
    fn a_crontab_line_names_its_times() {
        for t in times("0 2 * * *", 5) {
            assert_eq!((parts(t).2, parts(t).3), (2, 0));
        }
        let q = times("*/15 * * * *", 5);
        assert!(q.windows(2).all(|w| w[1] - w[0] == 900) && q.iter().all(|t| parts(*t).3 % 15 == 0));
        assert!(times("30 9-17/4 * * mon-fri", 12).iter().all(|t| [9, 13, 17].contains(&parts(*t).2) && (1..=5).contains(&parts(*t).4)));
        // Sunday is 0 and 7; a day of the month and one of the week: either will do.
        assert_eq!(Cron::parse("0 0 * * 7"), Cron::parse("0 0 * * 0"));
        assert!(times("0 0 1 * fri", 12).iter().all(|t| parts(*t).1 == 1 || parts(*t).4 == 5));
        assert!(times("0 0 1 * fri", 12).iter().any(|t| parts(*t).4 != 5));
        assert_eq!((parts(times("0 0 29 feb *", 1)[0]).0, parts(times("0 0 29 feb *", 1)[0]).1), (2, 29));
        assert_eq!(Cron::parse("@daily"), Cron::parse("0 0 * * *"));
        for (bad, why) in [("0 2 * *", "4 field"), ("60 * * * *", "not a minute"), ("0 2 * * fun", "not a day of the week"), ("*/0 * * * *", "above 0"), ("0 9-5 * * *", "backwards"), ("0 0 30 2 *", "never comes")] {
            let e = Cron::parse(bad).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    #[test]
    fn times_that_were_missed_are_made_up_for_once() {
        let s: Schedule = toml::from_str("cron = \"0 2 * * *\"\ngaps = true").unwrap();
        let two = next(&s, 1_797_900_000).unwrap();
        let due = |last: i64, now: i64| next(&s, last).is_some_and(|t| t <= now);
        assert!(!due(two - 60, two - 1) && due(two - 60, two) && !due(two, two + 60));
        assert!(due(two, two + 3 * 86400 + 5) && !due(two + 3 * 86400 + 5, two + 3 * 86400 + 600));
    }
}
