//! Whether a plugin is what the project agreed to, and who made it (ADR-SMT-049). The digest covers every file of
//! its folder; the signature is one of OpenSSH over the same list, so that a maker signs with the key it has.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};

use crate::local::Local;
use crate::plugin::Manifest;

/// The signature, in the plugin's folder. It is the one file that the digest leaves out.
pub const SIGNATURE: &str = "plugin.sig";
/// What the signature is for: one made for anything else does not count here.
const NAMESPACE: &str = "hobsmith-plugin";
/// The most a plugin may weigh.
const MOST: u64 = 50 * 1024 * 1024;

/// The list that is signed: name, version, and every file with its digest. Its own digest names the plugin's state.
fn listing(dir: &Path, m: &Manifest) -> Result<String> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    let mut size = 0;
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let p = e?.path();
            let rel = p.strip_prefix(dir)?.to_str().with_context(|| format!("{}: a name that is not UTF-8", p.display()))?.to_string();
            let meta = std::fs::symlink_metadata(&p)?;
            if rel.contains(['\n', '\r']) {
                bail!("{rel:?}: a name with a line break");
            }
            if meta.is_dir() {
                stack.push(p);
            } else if !meta.is_file() {
                // A link could lead to something that the digest does not cover.
                bail!("{rel} is not a plain file; a plugin has files and folders only");
            } else if rel != SIGNATURE {
                size += meta.len();
                if size > MOST {
                    bail!("the plugin is larger than {} MB", MOST / 1024 / 1024);
                }
                use std::os::unix::fs::PermissionsExt;
                files.push((rel, meta.permissions().mode() & 0o111 != 0, hex(&Sha256::digest(std::fs::read(&p)?))));
            }
        }
    }
    files.sort();
    let mut s = format!("hobsmith-plugin 1\nname {}\nversion {}\n", one_line(&m.name)?, one_line(&m.version)?);
    for (rel, runs, sum) in files {
        s.push_str(&format!("{sum} {} {rel}\n", if runs { "x" } else { "-" }));
    }
    Ok(s)
}

fn one_line(s: &str) -> Result<&str> {
    if s.is_empty() || s.contains(['\n', '\r']) { bail!("{s:?} is not a name or a version") } else { Ok(s) }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn digest(dir: &Path, m: &Manifest) -> Result<String> {
    Ok(format!("sha256:{}", hex(&Sha256::digest(listing(dir, m)?))))
}

/// Who signed a plugin.
#[derive(Debug, Clone, PartialEq)]
pub enum Signer {
    None,
    /// A good signature by a key of a publisher that local.toml names.
    Known(String),
    /// A good signature by a key nobody vouches for: its fingerprint.
    Unknown(String),
    /// The signature does not fit the files.
    Bad(String),
}

impl Signer {
    pub fn text(&self) -> String {
        match self {
            Signer::None => "not signed".into(),
            Signer::Known(p) => format!("signed by {p}, whom this machine trusts"),
            Signer::Unknown(k) => format!("signed with a key this machine does not know, {k}"),
            Signer::Bad(why) => format!("its signature is WRONG: {why}"),
        }
    }
}

/// `ssh-keygen -Y` with the list on its input. Its words, on success.
fn keygen(args: &[&std::ffi::OsStr], input: &str) -> Result<Result<String, String>> {
    let mut c = Command::new("ssh-keygen").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().context("starting ssh-keygen (OpenSSH 8.2 or newer), which checks signatures")?;
    let _ = c.stdin.take().expect("piped").write_all(input.as_bytes());
    let o = c.wait_with_output()?;
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)).trim().to_string();
    Ok(if o.status.success() { Ok(text) } else { Err(text) })
}

pub fn signer(dir: &Path, m: &Manifest, local: &Local) -> Result<Signer> {
    let sig = dir.join(SIGNATURE);
    if !sig.exists() {
        return Ok(Signer::None);
    }
    let list = listing(dir, m)?;
    let os = |s: &'static str| std::ffi::OsStr::new(s);
    // First whether it fits at all, whoever made it.
    let key = match keygen(&[os("-Y"), os("check-novalidate"), os("-n"), os(NAMESPACE), os("-s"), sig.as_os_str()], &list)? {
        Ok(t) => t.split_whitespace().find(|w| w.starts_with("SHA256:")).unwrap_or("(no fingerprint)").to_string(),
        Err(_) => return Ok(Signer::Bad("the files are not those that were signed, or it is not a signature for a plugin".into())),
    };
    for (name, p) in &local.publisher {
        let allowed = tempdir_file("signers", &p.keys.iter().map(|k| format!("publisher namespaces=\"{NAMESPACE}\" {}\n", k.trim())).collect::<String>())?;
        let ok = keygen(&[os("-Y"), os("verify"), os("-n"), os(NAMESPACE), os("-I"), os("publisher"), os("-f"), allowed.as_os_str(), os("-s"), sig.as_os_str()], &list);
        let _ = std::fs::remove_file(&allowed);
        if ok?.is_ok() {
            return Ok(Signer::Known(name.clone()));
        }
    }
    Ok(Signer::Unknown(key))
}

/// A file of our own, which nobody made before us.
fn tempdir_file(what: &str, text: &str) -> Result<std::path::PathBuf> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!("hobsmith-{what}-{}-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&p)?;
    f.write_all(text.as_bytes())?;
    Ok(p)
}

/// Sign the plugin in `dir` with a key of OpenSSH; a public key's private half may be in the agent.
pub fn sign(dir: &Path, m: &Manifest, key: &Path) -> Result<()> {
    let os = |s: &'static str| std::ffi::OsStr::new(s);
    let list = tempdir_file("list", &listing(dir, m)?)?;
    let made = list.with_file_name(format!("{}.sig", list.file_name().unwrap_or_default().to_string_lossy()));
    // On the terminal of the one who signs, for a passphrase.
    let ok = Command::new("ssh-keygen").args([os("-q"), os("-Y"), os("sign"), os("-n"), os(NAMESPACE), os("-f"), key.as_os_str(), list.as_os_str()]).status().context("starting ssh-keygen (OpenSSH 8.2 or newer)");
    let sig = std::fs::read(&made);
    let _ = std::fs::remove_file(&list);
    let _ = std::fs::remove_file(&made);
    if !ok?.success() {
        bail!("ssh-keygen did not sign with {}", key.display());
    }
    std::fs::write(dir.join(SIGNATURE), sig?)?;
    Ok(())
}

/// Whether version `a` is older than `b`: by its numbers, one after the other.
pub fn older(a: &str, b: &str) -> bool {
    let n = |v: &str| v.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse::<u64>().ok()).collect::<Vec<_>>();
    n(a) < n(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_digest_covers_every_file_and_a_signature_only_its_own_files() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join("p");
        std::fs::create_dir_all(d.join("lib")).unwrap();
        std::fs::write(d.join("a.py"), "1").unwrap();
        std::fs::write(d.join("lib/b.py"), "2").unwrap();
        let m: Manifest = toml::from_str("name = \"p\"\nversion = \"1.0\"").unwrap();
        let first = digest(&d, &m).unwrap();
        std::fs::write(d.join("lib/b.py"), "3").unwrap();
        assert_ne!(first, digest(&d, &m).unwrap());
        std::fs::write(d.join("lib/b.py"), "2").unwrap();
        assert_eq!(first, digest(&d, &m).unwrap());
        assert!(older("0.9.10", "0.10.0") && !older("1.0", "1.0") && !older("2", "1.9"));

        let key = |n: &str| {
            let k = t.path().join(n);
            Command::new("ssh-keygen").args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"]).arg(&k).status().is_ok_and(|s| s.success()).then_some(k)
        };
        let Some((ann, eve)) = key("ann").zip(key("eve")) else { return };
        let public = |k: &Path| std::fs::read_to_string(k.with_extension("pub")).unwrap();
        let local: Local = toml::from_str(&format!("[publisher.ann]\nkeys = [\"{}\"]\n", public(&ann).trim())).unwrap();
        assert_eq!(signer(&d, &m, &local).unwrap(), Signer::None);
        sign(&d, &m, &ann).unwrap();
        assert_eq!(signer(&d, &m, &local).unwrap(), Signer::Known("ann".into()));
        assert_eq!(first, digest(&d, &m).unwrap(), "the signature is not part of it");
        assert!(matches!(signer(&d, &m, &Local::default()).unwrap(), Signer::Unknown(k) if k.starts_with("SHA256:")));
        let newer: Manifest = toml::from_str("name = \"p\"\nversion = \"1.1\"").unwrap();
        assert!(matches!(signer(&d, &newer, &local).unwrap(), Signer::Bad(_)), "another version is another list");
        std::fs::write(d.join("a.py"), "evil").unwrap();
        assert!(matches!(signer(&d, &m, &local).unwrap(), Signer::Bad(_)));
        sign(&d, &m, &eve).unwrap();
        assert!(matches!(signer(&d, &m, &local).unwrap(), Signer::Unknown(_)));
        // A signature for something else is none for a plugin.
        std::fs::write(t.path().join("list"), listing(&d, &m).unwrap()).unwrap();
        Command::new("ssh-keygen").args(["-q", "-Y", "sign", "-n", "file", "-f"]).arg(&ann).arg(t.path().join("list")).status().unwrap();
        std::fs::copy(t.path().join("list.sig"), d.join(SIGNATURE)).unwrap();
        assert!(matches!(signer(&d, &m, &local).unwrap(), Signer::Bad(_)));
        std::os::unix::fs::symlink("/etc/passwd", d.join("link")).unwrap();
        assert!(digest(&d, &m).is_err());
    }
}
