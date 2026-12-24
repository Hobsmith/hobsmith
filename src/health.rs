//! Whether the service behind an agent is down (ADR-SMT-031): a model server that does not answer,
//! or a provider's rate limit that has been reached. A run that failed for one of these says
//! nothing about the item, so the drive waits instead of counting an attempt.

use std::io::{BufRead, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

/// What is down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Down {
    /// The model server at `addr` does not answer; `why` says how.
    Endpoint { addr: String, why: String },
    /// The provider's limit is reached. `until` is when it ends (seconds since 1970), if it said.
    RateLimit { window: String, until: Option<i64> },
}

impl Down {
    /// One line for the owner and for the event.
    pub fn what(&self) -> String {
        match self {
            Down::Endpoint { addr, why } => format!("the model server at {addr} does not answer ({why})"),
            Down::RateLimit { window, until: Some(t) } => format!("the provider's {window} limit is reached, until {}", crate::events::local_time(&epoch_rfc3339(*t))),
            Down::RateLimit { window, until: None } => format!("the provider's {window} limit is reached"),
        }
    }

    pub fn until(&self) -> Option<i64> {
        match self {
            Down::RateLimit { until, .. } => *until,
            Down::Endpoint { .. } => None,
        }
    }
}

pub(crate) fn epoch_rfc3339(t: i64) -> String {
    // The events module formats the current time only; a date from days since 1970 is enough here.
    let (days, rem) = (t.div_euclid(86400), t.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Ask a model server whether it is there: a connection and `GET /v1/models` that is answered with
/// 200 within a few seconds. `Err` says why not.
pub fn probe(addr: &str) -> Result<(), String> {
    let timeout = Duration::from_secs(5);
    let sock = addr.to_socket_addrs().map_err(|e| format!("no such address: {e}"))?.next().ok_or("no such address")?;
    let mut s = TcpStream::connect_timeout(&sock, timeout).map_err(|e| format!("connection failed: {e}"))?;
    let _ = s.set_read_timeout(Some(timeout));
    let _ = s.set_write_timeout(Some(timeout));
    s.write_all(format!("GET /v1/models HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").as_bytes()).map_err(|e| format!("request failed: {e}"))?;
    let mut head = [0u8; 32];
    let n = s.read(&mut head).map_err(|e| format!("no answer: {e}"))?;
    let line = String::from_utf8_lossy(&head[..n]).to_string();
    if line.split_whitespace().nth(1) == Some("200") { Ok(()) } else { Err(format!("answered `{}`", line.lines().next().unwrap_or("").trim())) }
}

/// Whether the log of a Claude Code or Copilot run says that the provider's limit stopped it: a rate-limit event
/// whose status is `rejected`, or an error result that names the usage limit.
pub fn rate_limit_in(log: &Path) -> Option<Down> {
    let f = std::fs::File::open(log).ok()?;
    let mut found = None;
    for line in std::io::BufReader::new(f).lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        match v["type"].as_str() {
            Some("rate_limit_event") if v["rate_limit_info"]["status"].as_str() == Some("rejected") => {
                let i = &v["rate_limit_info"];
                let until = i["resetsAt"].as_i64().map(|t| if t > 1_000_000_000_000 { t / 1000 } else { t });
                found = Some(Down::RateLimit { window: i["rateLimitType"].as_str().unwrap_or("rate").replace('_', " "), until });
            }
            Some("result") if v["is_error"].as_bool() == Some(true) => {
                let text = v["result"].as_str().unwrap_or("");
                let lower = text.to_lowercase();
                if lower.contains("usage limit") || lower.contains("limit reached") || lower.contains("rate limit") {
                    // "Claude AI usage limit reached|1760000000" gives the end after the bar.
                    let until = text.rsplit_once('|').and_then(|(_, t)| t.trim().parse::<i64>().ok());
                    let window = found.as_ref().and_then(|d| if let Down::RateLimit { window, .. } = d { Some(window.clone()) } else { None }).unwrap_or_else(|| "usage".into());
                    found = Some(Down::RateLimit { window, until: until.or(found.as_ref().and_then(Down::until)) });
                }
            }
            // Copilot CLI: 429 for too many requests, 402 for a quota that is used up. It does not say
            // until when.
            Some("session.error") => {
                let d = &v["data"];
                let kind = format!("{} {}", d["errorType"].as_str().unwrap_or(""), d["providerErrorCode"].as_str().unwrap_or("")).to_lowercase();
                let status = d["statusCode"].as_u64();
                if status == Some(402) || kind.contains("quota") {
                    found = Some(Down::RateLimit { window: "Copilot quota".into(), until: None });
                } else if status == Some(429) || kind.contains("rate_limit") {
                    found = Some(Down::RateLimit { window: "Copilot rate".into(), until: None });
                }
            }
            _ => {}
        }
    }
    found
}

/// Whether the service behind a run that failed is down: the profile's one model endpoint, if it
/// has one, then the provider's limit as the run's log shows it.
pub fn down(endpoint: Option<&str>, log: &Path) -> Option<Down> {
    if let Some(addr) = endpoint
        && let Err(why) = probe(addr)
    {
        return Some(Down::Endpoint { addr: addr.into(), why });
    }
    rate_limit_in(log)
}

/// How long to wait, and how often to look.
#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub poll: Duration,
    /// What to wait for a provider limit whose end is unknown, before trying again.
    pub unknown_limit: Duration,
    pub give_up: Duration,
}

impl Policy {
    pub fn new(give_up: Duration) -> Policy {
        Policy { poll: Duration::from_secs(30), unknown_limit: Duration::from_secs(900), give_up }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Waited {
    /// The service is back (or a limit has ended) after this long.
    Back(Duration),
    /// It was still down after the policy's limit.
    GaveUp(Duration),
}

/// Wait out `first`. `still_down` asks again (an endpoint is probed; a provider limit is over when
/// its time has passed), `now` is the time in seconds since 1970, `sleep` waits.
pub fn wait_out(first: &Down, policy: &Policy, mut still_down: impl FnMut() -> bool, mut now: impl FnMut() -> i64, mut sleep: impl FnMut(Duration)) -> Waited {
    let mut waited = Duration::ZERO;
    loop {
        if waited >= policy.give_up {
            return Waited::GaveUp(waited);
        }
        let step = match first {
            Down::RateLimit { until: Some(t), .. } => {
                let left = Duration::from_secs((t + 60 - now()).max(0) as u64);
                if left.is_zero() {
                    return Waited::Back(waited);
                }
                // A limit that ends after the owner's patience is not sat out.
                if left > policy.give_up - waited {
                    return Waited::GaveUp(waited);
                }
                left
            }
            Down::RateLimit { until: None, .. } => policy.unknown_limit.min(policy.give_up - waited),
            Down::Endpoint { .. } => policy.poll.min(policy.give_up - waited),
        };
        sleep(step);
        waited += step;
        match first {
            Down::Endpoint { .. } if still_down() => {}
            Down::Endpoint { .. } => return Waited::Back(waited),
            Down::RateLimit { until: None, .. } => return Waited::Back(waited),
            Down::RateLimit { until: Some(_), .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_port_is_down_and_an_answering_server_is_not() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap().to_string();
        let t = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut s, _) = l.accept().unwrap();
                let mut b = [0u8; 256];
                let _ = s.read(&mut b);
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
            }
        });
        assert_eq!(probe(&addr), Ok(()));
        assert!(down(Some(&addr), Path::new("/nonexistent")).is_none());
        t.join().unwrap();
        // The listener is gone: the port is closed.
        assert!(matches!(down(Some(&addr), Path::new("/nonexistent")), Some(Down::Endpoint { .. })));
    }

    #[test]
    fn a_rejected_limit_is_read_from_the_log_with_its_end() {
        let d = tempfile::tempdir().unwrap();
        let log = d.path().join("l.jsonl");
        std::fs::write(&log, "{\"type\":\"rate_limit_event\",\"rate_limit_info\":{\"status\":\"allowed_warning\",\"resetsAt\":5}}\n{\"type\":\"rate_limit_event\",\"rate_limit_info\":{\"status\":\"rejected\",\"resetsAt\":1797000000,\"rateLimitType\":\"seven_day\"}}\nnot json\n").unwrap();
        assert_eq!(rate_limit_in(&log), Some(Down::RateLimit { window: "seven day".into(), until: Some(1797000000) }));
        std::fs::write(&log, "{\"type\":\"result\",\"is_error\":true,\"result\":\"Claude AI usage limit reached|1797003600\"}\n").unwrap();
        assert_eq!(rate_limit_in(&log), Some(Down::RateLimit { window: "usage".into(), until: Some(1797003600) }));
        // A warning alone, or an ordinary error, is not an outage.
        std::fs::write(&log, "{\"type\":\"rate_limit_event\",\"rate_limit_info\":{\"status\":\"allowed_warning\"}}\n{\"type\":\"result\",\"is_error\":true,\"result\":\"the tests failed\"}\n").unwrap();
        assert_eq!(rate_limit_in(&log), None);
    }

    #[test]
    fn a_copilot_limit_is_read_from_the_log() {
        let t = tempfile::tempdir().unwrap();
        let log = t.path().join("log");
        // The events of Copilot CLI 1.0.129 on answers 429, 402 and 401.
        for (line, want) in [
            (r#"{"type":"session.error","data":{"errorType":"rate_limit","providerErrorCode":"rate_limited","message":"429 Rate limit exceeded","statusCode":429}}"#, Some("Copilot rate")),
            (r#"{"type":"session.error","data":{"errorType":"query","providerErrorCode":"quota_exceeded","message":"402 You have no quota","statusCode":402}}"#, Some("Copilot quota")),
            (r#"{"type":"session.error","data":{"errorType":"authentication","providerErrorCode":"invalid_api_key","message":"Authentication failed","statusCode":401}}"#, None),
        ] {
            std::fs::write(&log, format!("{line}\n")).unwrap();
            assert_eq!(rate_limit_in(&log), want.map(|w| Down::RateLimit { window: w.into(), until: None }));
        }
    }

    #[test]
    fn waiting_ends_when_the_service_is_back_or_after_the_limit() {
        let p = Policy { poll: Duration::from_secs(30), unknown_limit: Duration::from_secs(900), give_up: Duration::from_secs(300) };
        let ep = Down::Endpoint { addr: "x:1".into(), why: "refused".into() };
        let mut asked = 0;
        let (mut slept, clock) = (Duration::ZERO, std::cell::Cell::new(0i64));
        let r = wait_out(&ep, &p, || { asked += 1; asked < 4 }, || clock.get(), |d| { slept += d; clock.set(clock.get() + d.as_secs() as i64) });
        assert_eq!((r, slept), (Waited::Back(Duration::from_secs(120)), Duration::from_secs(120)));
        // Never back: give up after the limit, with the last step cut short.
        let r = wait_out(&ep, &p, || true, || 0, |_| {});
        assert_eq!(r, Waited::GaveUp(Duration::from_secs(300)));
        // A limit with a known end waits until a minute after it.
        let lim = Down::RateLimit { window: "seven day".into(), until: Some(1000) };
        let clock = std::cell::Cell::new(900i64);
        let r = wait_out(&lim, &Policy { give_up: Duration::from_secs(3600), ..p }, || true, || clock.get(), |d| clock.set(clock.get() + d.as_secs() as i64));
        assert_eq!(r, Waited::Back(Duration::from_secs(160)));
        // One that ends after the owner's limit is not waited for.
        let far = Down::RateLimit { window: "seven day".into(), until: Some(10_000_000) };
        assert_eq!(wait_out(&far, &p, || panic!("no looking"), || 0, |_| panic!("no sleeping")), Waited::GaveUp(Duration::ZERO));
        // One with no end is tried again after a quarter of an hour.
        let unk = Down::RateLimit { window: "usage".into(), until: None };
        assert_eq!(wait_out(&unk, &Policy { give_up: Duration::from_secs(3600), ..p }, || true, || 0, |_| {}), Waited::Back(Duration::from_secs(900)));
    }
}
