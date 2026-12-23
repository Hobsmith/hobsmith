//! Alarms (ADR-SMT-023): Hobsmith decides when one is due; a command of the owner's choice sends it.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::local::Local;

/// Run the owner's alarm command for an event, if one is set and the event is wanted. Never fails:
/// an alarm that cannot be sent is printed.
pub fn alarm(local: &Local, product: &str, event: &str, item: &str, message: &str) {
    // Every alarm is also an event of the product's stream (ADR-SMT-030), sent or not.
    if !cfg!(test) {
        let dir = crate::config::state_dir_of(product);
        if dir.is_dir() {
            let _ = crate::events::append(&dir.join(crate::events::FILE), "alarm", (!item.is_empty()).then_some(item), serde_json::json!({"name": event, "message": message}));
        }
    }
    let n = &local.notify;
    let Some((program, args)) = n.command.split_first() else { return };
    if n.events.as_ref().is_some_and(|e| !e.iter().any(|x| x == event)) {
        return;
    }
    let title = if item.is_empty() { format!("Hobsmith {product}: {event}") } else { format!("Hobsmith {product}: {item} {event}") };
    let started = Command::new(program)
        .args(args)
        .arg(&title)
        .arg(message)
        .env("HOBSMITH_PRODUCT", product)
        .env("HOBSMITH_EVENT", event)
        .env("HOBSMITH_ITEM", item)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match started {
        Ok(c) => c,
        Err(e) => {
            eprintln!("alarm not sent ({program}): {e}");
            return;
        }
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                if !st.success() {
                    eprintln!("alarm command {program} ended with {st}");
                }
                return;
            }
            Ok(None) if start.elapsed() < Duration::from_secs(10) => std::thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                eprintln!("alarm command {program} took more than 10 seconds and was stopped");
                return;
            }
        }
    }
}

/// The alarm event for the outcome of a run, if it calls for one.
pub fn event_of(outcome: &str) -> Option<&'static str> {
    match outcome {
        "passed" | "planned" | "blocked" | "waiting_owner" => Some("person"),
        "budget" => Some("budget"),
        "exhausted" | "stopped_early" | "failed" => Some("failed"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::{Local, Notify};

    #[test]
    fn alarm_runs_the_command_with_title_message_and_environment() {
        let d = tempfile::tempdir().unwrap();
        let out = d.path().join("got");
        let script = format!("printf '%s|%s|%s|%s|%s' \"$1\" \"$2\" \"$HOBSMITH_EVENT\" \"$HOBSMITH_ITEM\" \"$HOBSMITH_PRODUCT\" > {}", out.display());
        let local = Local { notify: Notify { command: vec!["sh".into(), "-c".into(), script, "alarm".into()], events: None }, ..Default::default() };
        alarm(&local, "P", "failed", "PI-1", "it broke");
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "Hobsmith P: PI-1 failed|it broke|failed|PI-1|P");
        let only_person = Local { notify: Notify { events: Some(vec!["person".into()]), ..local.notify }, ..Default::default() };
        std::fs::remove_file(&out).unwrap();
        alarm(&only_person, "P", "failed", "PI-1", "it broke");
        assert!(!out.exists());
    }

    #[test]
    fn events() {
        assert_eq!(event_of("passed"), Some("person"));
        assert_eq!(event_of("exhausted"), Some("failed"));
        assert_eq!(event_of("budget"), Some("budget"));
        assert_eq!(event_of("waiting"), None);
    }
}
