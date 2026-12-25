use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde_json::json;
use hobsmith::{config::{self, Config}, control, decide, drive, exit, init, journal::Journal, local, model, plan, repo, sandbox, tools};

#[derive(Parser)]
#[command(name = "hobsmith", version, about = "Plan and drive AI agents against a product's Syscribe model")]
struct Cli {
    /// Report as JSON (versioned shape) instead of text.
    #[arg(long, global = true)]
    json: bool,
    /// Work in this folder instead of the current one.
    #[arg(short = 'C', long, global = true)]
    dir: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum PluginCmd {
    /// Copy a plugin's folder into this product. It does nothing before it is enabled.
    Install {
        from: PathBuf,
        /// Although a newer version is there.
        #[arg(long)]
        older: bool,
    },
    /// Show what a plugin wants and who signed it, and agree to it as it is there now.
    Enable {
        name: String,
        /// Without being asked.
        #[arg(long)]
        yes: bool,
        /// Although somebody else, or nobody, signed this version.
        #[arg(long)]
        new_signer: bool,
    },
    /// Say who signed the plugin in this folder, and whether its files are those that were signed.
    Verify { dir: PathBuf },
    /// Sign the plugin in this folder with a key of OpenSSH.
    Sign {
        dir: PathBuf,
        /// The private key, or the public one when an ssh-agent has the private half.
        #[arg(long)]
        key: PathBuf,
    },
}

#[derive(Subcommand)]
enum Cmd {
    /// Set a project up in this folder, with the coding agent that is on this machine
    ///
    /// Never overwrites a file.
    Init {
        /// The project's name; the folder's, if not given.
        #[arg(long)]
        name: Option<String>,
        /// What the ids of model elements begin with, such as EX; made from the name, if not given.
        #[arg(long)]
        prefix: Option<String>,
        /// The coding agent: claude, opencode, copilot, pi, antigravity or muse. The first that is here, if not given.
        #[arg(long)]
        agent: Option<String>,
    },
    /// Print the manual: its topics, one topic, or `all`
    ///
    /// Written for a person and for an AI assistant (ADR-SMT-032). With `--out` it is written as files. Needs no product.
    Guide {
        /// A topic, or `all`. Without one, the list of topics.
        topic: Option<String>,
        /// Write `SKILL.md`, `hobsmith-manual.md` and one file for each topic into this folder.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Check the settings, the tools and the agents
    Check,
    /// Print the workflow of a kind of work
    ///
    /// Its own, or the default built from its older settings, as TOML to put under `[kind.<kind>.workflow]` (ADR-SMT-028).
    Graph {
        /// The kind's name.
        kind: String,
    },
    /// Say what would start next, and why the rest cannot
    ///
    /// Changes nothing.
    Next,
    /// Follow what happens, in the terminal
    ///
    /// With --json a snapshot followed by every event as JSON lines, or with --serve a read-only HTTP server for a viewer (ADR-SMT-030).
    Watch {
        /// Print the snapshot only, and end.
        #[arg(long)]
        once: bool,
        /// With --json: start after this event instead of with a snapshot.
        #[arg(long)]
        from: Option<u64>,
        /// Only this item's events.
        #[arg(long)]
        item: Option<String>,
        /// Serve the snapshot and the events over HTTP at this address (default 127.0.0.1:7878).
        #[arg(long, num_args = 0..=1, default_missing_value = "127.0.0.1:7878")]
        serve: Option<String>,
        /// With --serve: a page of the owner's to serve at `/`.
        #[arg(long)]
        page: Option<PathBuf>,
    },
    /// Show what an agent did on an item: tools, text and tokens
    Log {
        item: String,
        /// Keep following the stream.
        #[arg(long)]
        follow: bool,
    },
    /// Show how often each skill was given, and how often the work had to be done again
    Skills,
    /// Show what an item's agent would be told now, and why
    ///
    /// Nothing runs.
    Brief {
        item: String,
        /// The step of the item's workflow; without it, the one that comes next.
        step: Option<String>,
    },
    /// Show an item's way: steps, attempts, checks and reviews
    ///
    /// And what its last review found.
    History { item: String },
    /// Internal: the byte bridge used inside a sandbox (`tcp <addr> <socket>` or `unix <socket> <addr>`).
    #[command(hide = true)]
    Bridge { direction: String, from: String, to: String },
    /// Internal: an MCP server behind an answer to `server/discover`, for Copilot CLI.
    #[command(hide = true)]
    McpShim {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        server: Vec<String>,
    },
    /// Plan a goal: propose work items for it
    ///
    /// One planning round. The workflow approves the plan after its review, or you do if the project reserves that.
    Plan {
        /// The goal's id.
        goal: String,
    },
    /// Show what the gap rules find missing
    ///
    /// With a goal, write the work items for it (ADR-SMT-035).
    Gaps {
        /// The goal to write the items under.
        goal: Option<String>,
    },
    /// Start a task of `hobsmith/kinds.toml`, or list them
    ///
    /// Without a name, list the tasks and where those under way are. A driving process works on it; without one, it is run here (ADR-SMT-036).
    Task {
        task: Option<String>,
        #[arg(long)]
        by: Option<String>,
    },
    /// Try the reviewer on a result with a planted fault
    ///
    /// Or on one as it was (ADR-SMT-041), and show what the trials say so far. While a drive runs, use the action `hobsmith:trial` in a task.
    Trial {
        /// Only show what the trials say so far.
        #[arg(long)]
        report: bool,
        /// Strike out the trial of this number in the report: its fault does no harm.
        #[arg(long)]
        harmless: Option<usize>,
        /// The step of the workflow that is tried, such as `review`; the first that reviews, if not given.
        #[arg(long)]
        step: Option<String>,
        /// Plant the fault only in files under this path or pattern, such as `docs/**`; may be given more than once.
        #[arg(long = "in", value_name = "PATTERN")]
        within: Vec<String>,
    },
    /// Compare elements of the model with the text they cite
    ///
    /// Item by item (ADR-SMT-046), and print the gaps. Needs a kind with the action `hobsmith:check-sources`, and no running drive.
    Sources {
        /// The ids of the elements.
        #[arg(required = true)]
        ids: Vec<String>,
        /// The commit that has them.
        #[arg(long, default_value = "HEAD")]
        commit: String,
    },
    /// Show the plugins, and whether they are enabled
    ///
    /// With what they bring and do (ADR-SMT-048).
    Plugins,
    /// Install, enable, check or sign a plugin
    ///
    /// See ADR-SMT-049.
    Plugin {
        #[command(subcommand)]
        what: PluginCmd,
    },
    /// Show the actions of plugins that wait for you
    ///
    /// With everything they would do.
    Approvals,
    /// Allow an action that waits
    ///
    /// `hobsmith approvals` lists them.
    Allow {
        id: i64,
        #[arg(long)]
        by: Option<String>,
    },
    /// Refuse an action that waits
    ///
    /// Its task goes on without it.
    Refuse {
        id: i64,
        /// Why, for the task and the record.
        #[arg(default_value = "")]
        why: String,
        #[arg(long)]
        by: Option<String>,
    },
    /// Show the schedules, their last run and their next
    ///
    /// A driving process carries them out (ADR-SMT-036).
    Schedule,
    /// Look for work of a goal that nobody asked for
    ///
    /// The scout of the goal's kind does it, now (ADR-SMT-035).
    Scout {
        /// The goal's id.
        goal: String,
    },
    /// Bring the model up to date with your decisions
    ///
    /// Release approved planned items, and mark done the items whose review branch has been merged. A drive does it by itself.
    Reconcile,
    /// Show what runs and what needs you
    ///
    /// Exits 1 when the driver is stalled, 2 when something waits on a person (ADR-SMT-023).
    Status {
        /// Also send the `stalled` alarm when the driver is stalled (for a timer of the owner's).
        #[arg(long)]
        alarm: bool,
        /// Show instead, per workflow node and variant, how many visits led to each verdict
        /// (ADR-SMT-029).
        #[arg(long)]
        content: bool,
        /// Show instead what the attempts used: time, tokens and cost, by profile, model and kind of work.
        #[arg(long)]
        usage: bool,
        /// With --usage: only the last so many days.
        #[arg(long, requires = "usage")]
        days: Option<u32>,
    },
    /// Work until everything is done or waits for you
    ///
    /// It runs every item that can start and plans every goal that needs it.
    Drive {
        /// Do not end when nothing can start: wait for a decision or a change, and go on.
        #[arg(long)]
        stay: bool,
    },
    /// Answer a question, such as `hobsmith answer PI-XX-007#Q2 "Yes"`
    ///
    /// Like the other decisions, it is applied at once, also while a drive is running (ADR-SMT-034).
    Answer {
        /// The question, as `<element>#<question>`.
        question: String,
        text: String,
        /// Who decides; the name in git's configuration if not given.
        #[arg(long)]
        by: Option<String>,
    },
    /// Accept a result that waits on its branch, and merge it
    ///
    /// The item is done then, and the review's open findings go into a follow-up item.
    Accept {
        item: String,
        #[arg(long)]
        by: Option<String>,
    },
    /// Say how pressing an item is
    ///
    /// The most pressing one that is ready starts next, and an urgent one makes a running item stop after its current step (ADR-SMT-035).
    Priority {
        item: String,
        #[arg(value_enum)]
        priority: hobsmith::priority::Priority,
        #[arg(long)]
        by: Option<String>,
    },
    /// Give a waiting result back to its author, with your notes
    SendBack {
        item: String,
        /// What to change.
        notes: String,
        #[arg(long)]
        by: Option<String>,
    },
    /// Tell an item's author something, also while it works
    ///
    /// Its author goes on from the result with it after the current step, and the reviewers judge by it.
    Note {
        item: String,
        /// What is to be done besides, or otherwise.
        text: String,
        #[arg(long)]
        by: Option<String>,
    },
    /// Serve a page on this machine to follow the work and decide
    ///
    /// It answers questions and decides on results too (ADR-SMT-040). Prints its address, which holds a token.
    Web {
        /// The address to listen on; one of this machine only.
        #[arg(long, default_value = "127.0.0.1:7879")]
        listen: String,
        /// Answer also to this name, for a proxy on this machine that takes HTTPS for it, such as
        /// `tailscale serve`: the machine's full name in the tailnet.
        #[arg(long)]
        name: Option<String>,
        /// Make a new token; addresses given out before no longer work.
        #[arg(long)]
        new_token: bool,
        /// Who decides on the page; the name in git's configuration if not given.
        #[arg(long)]
        by: Option<String>,
    },
    /// Start nothing more until `hobsmith resume`
    ///
    /// Each running item finishes its current step first.
    Pause,
    /// Lift a pause
    Resume,
    /// End the drive after the current steps
    ///
    /// The items go on from there in the next one.
    Stop {
        /// End it now: the current step is cut short, and the files it wrote are kept.
        #[arg(long)]
        now: bool,
    },
    /// Work on one item only
    ///
    /// Until it passes, is blocked or runs out of attempts. Its workflow says what becomes of a passed result: `hobsmith:merge` merges it, `hobsmith:hold` leaves it on the branch `hobsmith/<id>` for you.
    Run {
        /// The work item's id.
        item: String,
    },
}

/// The commands as `hobsmith --help` shows them: what is needed every day first.
const GROUPS: &[(&str, &[&str])] = &[
    ("Every day", &["init", "check", "drive", "status", "web", "pause", "resume", "stop"]),
    ("Your decisions", &["answer", "accept", "send-back", "note", "priority", "approvals", "allow", "refuse"]),
    ("See more", &["next", "watch", "history", "log", "brief", "skills", "schedule"]),
    ("Do one thing now", &["run", "plan", "gaps", "task", "scout", "sources", "trial", "reconcile"]),
    ("Set up and extend", &["guide", "graph", "plugins", "plugin"]),
];

fn command() -> clap::Command {
    let cmd = <Cli as clap::CommandFactory>::command();
    let mut list = String::new();
    for (title, names) in GROUPS {
        list.push_str(&format!("{title}:\n"));
        for name in *names {
            let about = cmd.find_subcommand(name).and_then(|c| c.get_about()).map(|a| a.to_string()).unwrap_or_default();
            list.push_str(&format!("  {name:<10} {about}\n"));
        }
        list.push('\n');
    }
    cmd.help_template(format!("{{about}}\n\n{{usage-heading}} {{usage}}\n\n{list}Options:\n{{options}}\n\n`hobsmith help <command>` says more about one. `hobsmith guide` is the manual."))
}

const SHAPE: u32 = 1;

/// What `hobsmith next` would do, as JSON, for a snapshot.
fn next_actions(cfg: &Config) -> Result<serde_json::Value> {
    let mut client = model::ModelClient::start(&cfg.model_dir())?;
    Ok(serde_json::to_value(drive::actions(cfg, &mut client)?)?)
}

fn main() -> ExitCode {
    let cli = <Cli as clap::FromArgMatches>::from_arg_matches(&command().get_matches()).unwrap_or_else(|e| e.exit());
    // A command that only prints ends quietly when its reader does (`hobsmith log X | head`).
    if matches!(cli.cmd, Cmd::Brief { .. } | Cmd::Skills | Cmd::Log { .. } | Cmd::History { .. } | Cmd::Guide { .. } | Cmd::Next | Cmd::Approvals | Cmd::Check | Cmd::Plugins | Cmd::Status { alarm: false, .. }) {
        // SAFETY: before any thread is started.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    }
    match run(&cli) {
        Ok(code) => ExitCode::from(code as u8),
        Err(e) => {
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "error": format!("{e:#}")}));
            } else {
                eprintln!("hobsmith: {e:#}");
            }
            ExitCode::from(exit::HOBSMITH_ERROR as u8)
        }
    }
}

fn run(cli: &Cli) -> Result<i32> {
    let here = match &cli.dir {
        Some(d) => d.clone(),
        None => std::env::current_dir().context("reading the current folder")?,
    };
    match &cli.cmd {
        Cmd::Guide { topic, out } => {
            let cmd = command();
            if let Some(dir) = out {
                let files = hobsmith::guide::write_to(dir, &cmd)?;
                for f in files {
                    println!("wrote      {}", f.display());
                }
            } else {
                match topic.as_deref() {
                    None => print!("{}", hobsmith::guide::index(&cmd)),
                    Some("all") => print!("{}", hobsmith::guide::manual(&cmd)),
                    Some(t) => print!("{}", hobsmith::guide::topic(&cmd, t)?),
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Init { name, prefix, agent } => {
            use hobsmith::agents;
            let folder = here.canonicalize()?.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Product".into());
            let name = name.clone().unwrap_or(folder);
            let prefix = prefix.clone().unwrap_or_else(|| init::prefix_of(&name));
            let found = match agent {
                Some(a) => {
                    let known = || agents::KNOWN.iter().map(|k| k.name).collect::<Vec<_>>().join(", ");
                    let a = agents::Agent::by_name(a).with_context(|| format!("no agent `{a}`; Hobsmith knows {}", known()))?;
                    let at = a.found();
                    Some((a, at.clone().flatten(), at.is_some()))
                }
                None => agents::here().map(|(a, p)| (a, p, true)),
            };
            let report = init::init(&here, &name, &prefix)?;
            let (a, program, is_here) = found.unwrap_or((agents::KNOWN[0], None, false));
            let fresh = report.added.iter().any(|f| f == "hobsmith/profiles.toml");
            if fresh {
                std::fs::write(here.join("hobsmith/profiles.toml"), a.profiles(program.as_deref()))?;
            }
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "added": report.added, "unchanged": report.unchanged, "agent": fresh.then_some(a.name), "agent_is_here": is_here}));
            } else {
                for a in &report.added {
                    println!("added      {a}");
                }
                for u in &report.unchanged {
                    println!("unchanged  {u}");
                }
                if fresh {
                    println!("\nagent      {}, with the model that it is set to{}", a.title, if is_here { "" } else { ". It is NOT here yet: install it, or name another with `hobsmith init --agent` after removing hobsmith/profiles.toml" });
                    println!("           {}.", a.confined);
                    println!("           Not signed in yet? {}.", a.sign_in);
                }
                println!("\nNext: `hobsmith check`, then `git add -A && git commit -m Begin`. `hobsmith guide setup` goes through all that can be set.");
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Next => {
            let root = find_root(&here)?;
            let cfg = Config::load(&root)?;
            let problems = cfg.problems();
            if !problems.is_empty() {
                anyhow::bail!("the configuration has {} problem(s); run `hobsmith check`", problems.len());
            }
            let mut client = model::ModelClient::start(&cfg.model_dir())?;
            let actions = drive::actions(&cfg, &mut client)?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "actions": actions}));
            } else {
                for a in &actions {
                    match a {
                        decide::Action::Plan { item, name, planner } => println!("plan     {item}  {name}  (planner: {planner})"),
                        decide::Action::Drive { item, name, kind, priority } => {
                            let p = if *priority == Default::default() { String::new() } else { format!(", {}", priority.as_str()) };
                            println!("drive    {item}  {name}  (kind: {kind}{p})");
                        }
                        decide::Action::NotReady { item, reason, whose_turn } => println!("waiting  {item}  {reason}  (turn: {whose_turn})"),
                    }
                }
                for item in hobsmith::priority::misplaced(&hobsmith::gaps::elements(&cfg.model_dir())) {
                    println!("warn     {item}  keeps its priority in the `Hobsmith::WorkItem` metadata; set it with `hobsmith priority {item} <level>`");
                }
                if actions.is_empty() {
                    println!("nothing to do: no work item is open");
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Plan { goal } | Cmd::Scout { goal } => {
            let cfg = load_checked(&here)?;
            let journal = Journal::open(&cfg.journal_path())?;
            let _lock = take_product(&cfg, &journal, cli.json)?;
            let local = local::load()?;
            let quiet = cli.json;
            let mut say = |m: &str| {
                if !quiet {
                    eprintln!("{m}");
                }
            };
            let scouting = matches!(cli.cmd, Cmd::Scout { .. });
            let out = if scouting { drive::scout_goal(&cfg, &local, &journal, goal, &mut say)? } else { drive::plan_round(&cfg, &local, &journal, goal, &mut say)? };
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "plan": out}));
            } else if out.items.is_empty() && !out.approved {
                println!("{}: reached, says the planner; `hobsmith answer {}#{} yes` closes it, or say what is missing", out.goal, out.goal, out.question);
            } else if out.items.is_empty() {
                println!("{}: nothing to propose", out.goal);
            } else if out.question.is_empty() {
                println!("{}: the gap rules wrote {}; committed {}", out.goal, out.items.join(", "), out.commit);
            } else {
                println!("{} planned in {} attempt(s): {}", out.goal, out.attempts, out.items.join(", "));
                if out.approved {
                    println!("committed {}; approved by the workflow ({}#{})", out.commit, out.goal, out.question);
                } else {
                    println!("committed {}; waiting on the owner's answer to {}#{}", out.commit, out.goal, out.question);
                    println!("approve with:  syscribe -m {} set {} question.answer {} text=approve --as-human", cfg.project.product.model, out.goal, out.question);
                }
            }
            if out.approved {
                return Ok(exit::SUCCESS);
            }
            hobsmith::notify::alarm(&local, &cfg.project.product.name, "person", &out.goal, &if out.items.is_empty() { format!("the goal is reached, says the planner; answer {}#{}", out.goal, out.question) } else { format!("{} item(s) planned; approve with {}#{}", out.items.len(), out.goal, out.question) });
            Ok(exit::WAITING_ON_PERSON)
        }
        Cmd::Task { task: None, .. } => {
            let cfg = load_checked(&here)?;
            let way = hobsmith::task::under_way(&cfg);
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "tasks": cfg.kinds.task, "under_way": way}));
                return Ok(exit::SUCCESS);
            }
            for (n, t) in &cfg.kinds.task {
                println!("task      {n}  {}", t.description.as_deref().unwrap_or(""));
            }
            if cfg.kinds.task.is_empty() {
                println!("no task is defined in hobsmith/kinds.toml (`[task.<name>]`)");
            }
            for s in way {
                let at: Vec<String> = s.calls.iter().map(|f| format!("{} at `{}`", f.task, f.node)).collect();
                println!("under way {}  (started by {})", at.join(", in it "), s.by);
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Task { task: Some(task), by } => {
            let cfg = load_checked(&here)?;
            control::refuse_agents()?;
            if hobsmith::lock::driver(&cfg).is_some() {
                return decide_now(cli, &here, by, |by| control::Decision::Task { task: task.clone(), by });
            }
            let journal = Journal::open(&cfg.journal_path())?;
            let _lock = take_product(&cfg, &journal, cli.json)?;
            hobsmith::task::start(&cfg, task, by.as_deref().unwrap_or("owner"))?;
            let local = local::load()?;
            loop {
                let state = hobsmith::task::under_way(&cfg).into_iter().find(|s| &s.name == task).context("the task is gone")?;
                let have = hobsmith::task::needs(&cfg, &state);
                if let hobsmith::task::Needs::Deed(id) = &have
                    && journal.deed(*id)?.is_some_and(|d| d.status == "waiting")
                {
                    say_done(cli, true, &format!("task `{task}`: action {id} waits for you (`hobsmith approvals`); a drive goes on with the task after your answer"));
                    return Ok(exit::WAITING_ON_PERSON);
                }
                match hobsmith::task::walk(&cfg, &local, &journal, task, &have, &mut |m| eprintln!("{m}"))? {
                    hobsmith::task::Stretch::Over(t) => {
                        say_done(cli, true, &format!("task `{task}` is over: {t}"));
                        return Ok(exit::SUCCESS);
                    }
                    hobsmith::task::Stretch::Later if control::halted(&cfg) => {
                        say_done(cli, true, "paused; `hobsmith resume` lifts it");
                        return Ok(exit::SUCCESS);
                    }
                    hobsmith::task::Stretch::Later => {}
                }
            }
        }
        Cmd::Trial { report, harmless, step, within } => {
            let cfg = load_checked(&here)?;
            if let Some(n) = harmless {
                control::refuse_agents()?;
                eprintln!("{}\n", hobsmith::trial::strike(&cfg, *n)?);
            } else if !*report {
                let journal = Journal::open(&cfg.journal_path())?;
                let _lock = take_product(&cfg, &journal, cli.json)?;
                eprintln!("{}\n", hobsmith::trial::run(&cfg, &local::load()?, &journal, &hobsmith::trial::Choice { step: step.clone(), within: within.clone() }, &mut |m| eprintln!("{m}"))?);
            }
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "trials": hobsmith::trial::all(&cfg)}));
            } else {
                print!("{}", hobsmith::trial::report(&cfg));
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Sources { ids, commit } => {
            let cfg = load_checked(&here)?;
            let node = cfg.kinds.kind.values().filter_map(|k| k.workflow.as_ref()).flat_map(|w| w.node.values()).find(|n| n.action.as_deref() == Some("hobsmith:check-sources"));
            let Some((profile, template)) = node.and_then(|n| n.profile.as_deref().zip(n.template.as_deref())) else {
                anyhow::bail!("no kind has a node with the action `hobsmith:check-sources`");
            };
            let journal = Journal::open(&cfg.journal_path())?;
            let _lock = take_product(&cfg, &journal, cli.json)?;
            let o = hobsmith::sources::some(&cfg, &local::load()?, &journal, commit, ids, &hobsmith::sources::Judge { profile, template }, &mut |m| eprintln!("{m}"))?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "gaps": o.gaps(), "clauses": o.clauses, "unfounded": o.unfounded, "note": o.note}));
            } else {
                println!("{}\n{}", hobsmith::sources::line(&o), hobsmith::sources::list(&o.gaps()));
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Plugins => {
            let cfg = Config::load(&find_root(&here)?)?;
            let all = hobsmith::plugin::installed(&cfg.root);
            let counts = Journal::open(&cfg.journal_path())?.event_counts()?;
            let trusted = local::load()?;
            if cli.json {
                let v: Vec<_> = all.iter().map(|(n, m)| json!({"name": n, "enabled": cfg.plugins.contains_key(n), "manifest": m.as_ref().ok(), "error": m.as_ref().err().map(|e| format!("{e:#}"))})).collect();
                println!("{}", json!({"shape": SHAPE, "plugins": v, "events": counts}));
                return Ok(exit::SUCCESS);
            }
            if all.is_empty() {
                println!("there is no plugin in {}/", hobsmith::plugin::DIR);
            }
            for (n, m) in &all {
                let m = match m {
                    Ok(m) => m,
                    Err(e) => {
                        println!("{n}  cannot be read: {e:#}");
                        continue;
                    }
                };
                let on = if cfg.plugins.contains_key(n) { "enabled" } else if cfg.project.plugin.contains_key(n) { "NOT enabled: it is not what the project agreed to (`hobsmith check`)" } else { "not enabled" };
                println!("{n} {}  {on}  {}", m.version, m.description);
                for (e, x) in &m.event {
                    let had: Vec<String> = counts.iter().filter(|c| c.0 == format!("{n}/{e}")).map(|c| format!("{} {}", c.2, c.1)).collect();
                    println!("  event   {n}/{e}  every {}  {}{}", x.every, x.description, if had.is_empty() { String::new() } else { format!("  ({})", had.join(", ")) });
                }
                for a in m.action.keys() {
                    let name = format!("{}{n}/{a}", hobsmith::plugin::PREFIX);
                    let ask = hobsmith::plugin::needs_person(&cfg, &name).unwrap_or(m.action[a].approval != "none");
                    println!("  action  {name}  {}  {}", if ask { "a person allows each" } else { "needs nobody" }, m.action[a].description);
                }
                let free = cfg.project.plugin.get(n).is_some_and(|p| p.unconfined);
                println!("  may     network: {}; secrets: {}; folders of settings: {}{}", or_none(&m.needs.network), or_none(&m.needs.secrets), or_none(&m.needs.folders), if free { "   BUT IT IS NOT CONFINED: it has all your rights" } else { "" });
                println!("  {}", hobsmith::trust::signer(&cfg.root.join(hobsmith::plugin::DIR).join(n), m, &trusted)?.text());
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Plugin { what } => {
            use hobsmith::{plugin, trust};
            let manifest = |dir: &std::path::Path| -> Result<plugin::Manifest> { Ok(toml::from_str(&std::fs::read_to_string(dir.join(plugin::FILE)).with_context(|| format!("reading {}", dir.join(plugin::FILE).display()))?)?) };
            // What runs on this machine is for a person to say.
            control::refuse_agents()?;
            match what {
                PluginCmd::Install { from, older } => {
                    let cfg = Config::load(&find_root(&here)?)?;
                    let m = plugin::install(&cfg.root, from, *older)?;
                    let dir = cfg.root.join(plugin::DIR).join(&m.name);
                    println!("{}  {}\n\nIt is in {}/{} and does nothing yet. Read it, then: hobsmith plugin enable {}", plugin::wants(&m), trust::signer(&dir, &m, &local::load()?)?.text(), plugin::DIR, m.name, m.name);
                }
                PluginCmd::Enable { name, yes, new_signer } => {
                    let cfg = Config::load(&find_root(&here)?)?;
                    let local = local::load()?;
                    let dir = cfg.root.join(plugin::DIR).join(name);
                    let m = manifest(&dir)?;
                    println!("{}  {}", plugin::wants(&m), trust::signer(&dir, &m, &local)?.text());
                    if !yes {
                        use std::io::{IsTerminal, Write};
                        if !std::io::stdin().is_terminal() {
                            anyhow::bail!("say `--yes` to enable it without being asked");
                        }
                        print!("\nEnable it in this project? [y/N] ");
                        std::io::stdout().flush()?;
                        let mut a = String::new();
                        std::io::stdin().read_line(&mut a)?;
                        if !a.trim().eq_ignore_ascii_case("y") {
                            println!("not enabled");
                            return Ok(exit::SUCCESS);
                        }
                    }
                    say_done(cli, true, &plugin::enable(&cfg, &local, name, *new_signer)?);
                }
                PluginCmd::Verify { dir } => {
                    let m = manifest(dir)?;
                    let s = trust::signer(dir, &m, &local::load()?)?;
                    println!("{} {}  {}\n{}", m.name, m.version, trust::digest(dir, &m)?, s.text());
                    return Ok(if matches!(s, trust::Signer::Bad(_)) { exit::FAILED } else { exit::SUCCESS });
                }
                PluginCmd::Sign { dir, key } => {
                    let m = manifest(dir)?;
                    trust::sign(dir, &m, key)?;
                    say_done(cli, true, &format!("{} {} is signed: {}", m.name, m.version, dir.join(trust::SIGNATURE).display()));
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Approvals => {
            let cfg = Config::load(&find_root(&here)?)?;
            let all = hobsmith::plugin::waiting(&cfg);
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "approvals": all}));
                return Ok(exit::SUCCESS);
            }
            for d in &all {
                println!("{}  {}  for task {}, since {} UTC", d.id, d.action, d.task, d.at);
                if !d.note.is_empty() {
                    println!("    note: {}", d.note);
                }
                for (k, v) in hobsmith::plugin::fields(&cfg, d) {
                    println!("    {k}: {}", v.replace('\n', "\n        "));
                }
            }
            println!("{}", if all.is_empty() { "no action waits for you" } else { "\nhobsmith allow <number>, or hobsmith refuse <number> \"why\"" });
            Ok(exit::SUCCESS)
        }
        Cmd::Allow { .. } | Cmd::Refuse { .. } => {
            control::refuse_agents()?;
            let cfg = Config::load(&find_root(&here)?)?;
            let (id, allow, by, why) = match &cli.cmd {
                Cmd::Allow { id, by } => (*id, true, by, ""),
                Cmd::Refuse { id, why, by } => (*id, false, by, why.as_str()),
                _ => unreachable!(),
            };
            let text = hobsmith::plugin::answer(&cfg, id, allow, by.as_deref().unwrap_or("owner"), why)?;
            say_done(cli, true, &text);
            Ok(exit::SUCCESS)
        }
        Cmd::Schedule => {
            let cfg = load_checked(&here)?;
            let last = hobsmith::schedule::last_runs(&cfg);
            let now = hobsmith::lock::epoch_now() as i64;
            let time = |t: i64| hobsmith::events::local_epoch(t).unwrap_or_default();
            let rows: Vec<_> = cfg.kinds.schedule.iter().map(|(n, s)| (n, s, last.get(n).copied(), hobsmith::schedule::next(s, last.get(n).copied().unwrap_or(now)))).collect();
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "schedules": rows.iter().map(|(n, s, l, x)| json!({"name": n, "schedule": s, "last": l, "next": x})).collect::<Vec<_>>()}));
                return Ok(exit::SUCCESS);
            }
            if rows.is_empty() {
                println!("no schedule is defined in hobsmith/kinds.toml (`[schedule.<name>]`)");
            }
            for (n, s, l, x) in rows {
                let what = if let Some(t) = &s.task { t.as_str() } else if s.command.is_some() { "command" } else if s.item.is_some() { "item" } else if s.gaps { "gaps" } else { "scout" };
                let next = match x {
                    Some(t) if t <= now => "as soon as a drive runs".to_string(),
                    Some(t) => time(t),
                    None => "never".into(),
                };
                println!("{n:<20} {what:<12} {:<20} next {next}, last {}", s.cron.as_deref().unwrap_or("after a merge"), l.map(time).unwrap_or_else(|| "never".into()));
            }
            if hobsmith::lock::driver(&cfg).is_none() {
                println!("no drive is running; `hobsmith drive --stay` keeps the time");
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Gaps { goal } => {
            let cfg = load_checked(&here)?;
            let written = match goal {
                None => vec![],
                Some(g) => {
                    let journal = Journal::open(&cfg.journal_path())?;
                    let _lock = take_product(&cfg, &journal, cli.json)?;
                    hobsmith::gaps::write(&cfg, &journal, &mut model::ModelClient::start(&cfg.model_dir())?, g, None, &mut |m| eprintln!("{m}"))?
                }
            };
            let found = hobsmith::gaps::report(&cfg)?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "gaps": found, "written": written}));
                return Ok(exit::SUCCESS);
            }
            if found.is_empty() {
                println!("no gap rule is defined in hobsmith/kinds.toml (`[gap.<name>]`)");
            }
            for r in &found {
                println!("{}: {} new, {} planned, {} left by a finished item", r.rule, r.new.len(), r.planned.len(), r.left.len());
                for (what, list) in [("new", &r.new), ("planned", &r.planned), ("left", &r.left)] {
                    for f in list {
                        println!("  {what:<8} {}  {}", f.id, f.name);
                    }
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Bridge { direction, from, to } => {
            match direction.as_str() {
                "tcp" => hobsmith::bridge::tcp_to_unix(from, std::path::Path::new(to))?,
                "unix" => hobsmith::bridge::unix_to_tcp(std::path::Path::new(from), to)?,
                other => anyhow::bail!("bridge direction `{other}`: use tcp or unix"),
            }
            Ok(exit::SUCCESS)
        }
        Cmd::McpShim { server } => {
            hobsmith::bridge::mcp_shim(server)?;
            Ok(exit::SUCCESS)
        }
        Cmd::Reconcile => {
            let cfg = load_checked(&here)?;
            let journal = Journal::open(&cfg.journal_path())?;
            let _lock = take_product(&cfg, &journal, cli.json)?;
            let mut client = model::ModelClient::start(&cfg.model_dir())?;
            let merged = drive::record_merged(&cfg, &mut client)?;
            for m in &merged {
                if !cli.json {
                    println!("done      {}: {m}", m.item);
                }
            }
            let (released, refused) = plan::release_approved(&mut client)?;
            if let Some((first, rest)) = released.split_first() {
                drive::commit_model_files(&cfg.root, &mut client, first, rest, &format!("Release approved work items: {}", released.join(", ")))?;
            }
            let reached = drive::close_goals(&cfg, &mut client, &mut |_| {})?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "reached": reached, "done": merged.iter().filter(|m| !m.again).map(|m| &m.item).collect::<Vec<_>>(), "done_for_this_time": merged.iter().filter(|m| m.again).map(|m| &m.item).collect::<Vec<_>>(), "released": released, "not_approved": refused}));
            } else {
                for r in &reached {
                    println!("done      {r}: reached, by a person's word");
                }
                for r in &released {
                    println!("released  {r}");
                }
                for r in &refused {
                    println!("not approved  {r}");
                }
                if merged.is_empty() && released.is_empty() && refused.is_empty() && reached.is_empty() {
                    println!("nothing to release");
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Answer { question, text, by } => {
            let (item, q) = question.split_once('#').with_context(|| format!("`{question}` is not `<element>#<question>`, such as PI-XX-007#Q2"))?;
            decide_now(cli, &here, by, |by| control::Decision::Answer { item: item.into(), question: q.into(), text: text.clone(), by })
        }
        Cmd::Web { listen, name, new_token, by } => {
            control::refuse_agents()?;
            let cfg = load_checked(&here)?;
            let by = match by {
                Some(b) => b.clone(),
                None => hobsmith::workspace::git(&cfg.root, &["config", "user.name"]).context("who decides? give --by <name>, or set git's user.name")?,
            };
            hobsmith::web::serve(move || load_checked(&here), listen, name.as_deref(), &by, *new_token)?;
            Ok(exit::SUCCESS)
        }
        Cmd::Accept { item, by } => decide_now(cli, &here, by, |by| control::Decision::Accept { item: item.clone(), by }),
        Cmd::Priority { item, priority, by } => decide_now(cli, &here, by, |by| control::Decision::Priority { item: item.clone(), priority: *priority, by }),
        Cmd::Note { item, text, by } => decide_now(cli, &here, by, |by| control::Decision::Note { item: item.clone(), text: text.clone(), by }),
        Cmd::SendBack { item, notes, by } => decide_now(cli, &here, by, |by| control::Decision::SendBack { item: item.clone(), text: notes.clone(), by }),
        Cmd::Pause | Cmd::Resume | Cmd::Stop { .. } => {
            control::refuse_agents()?;
            let cfg = load_checked(&here)?;
            let driver = hobsmith::lock::driver(&cfg);
            let text = match &cli.cmd {
                Cmd::Pause => {
                    control::set_mode(&cfg, Some(control::Mode::Pause))?;
                    "paused: running items stop after their current step; `hobsmith resume` goes on".to_string()
                }
                Cmd::Resume => {
                    control::set_mode(&cfg, None)?;
                    if driver.is_some() { "resumed".into() } else { "the pause is lifted; no drive is running".into() }
                }
                Cmd::Stop { now } => {
                    let Some(pid) = driver else { anyhow::bail!("no drive is running") };
                    if *now {
                        hobsmith::lock::end_driver(pid)?;
                        format!("process {pid} is told to end now; the next drive goes on from the files its agents wrote")
                    } else {
                        control::set_mode(&cfg, Some(control::Mode::Stop))?;
                        format!("process {pid} ends when its running items have finished their current step")
                    }
                }
                _ => unreachable!("matched above"),
            };
            say_done(cli, true, &text);
            Ok(exit::SUCCESS)
        }
        Cmd::Drive { stay } => {
            let cfg = load_checked(&here)?;
            let journal = Journal::open(&cfg.journal_path())?;
            let _lock = take_product(&cfg, &journal, cli.json)?;
            drop(journal);
            let local = local::load()?;
            let quiet = cli.json;
            let say = move |m: &str| {
                if !quiet {
                    eprintln!("{m}");
                }
            };
            if *stay {
                drive::stay(&|| load_checked(&here), &local, &say)?;
                return Ok(exit::SUCCESS);
            }
            let report = drive::drive(&|| load_checked(&here), &local, &say)?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "drive": report}));
            } else {
                for r in &report.results {
                    println!("{:<10} {}  {}", r.0, r.1, r.2);
                }
                for w in &report.waiting {
                    println!("waiting    {}  {}  (turn: {})", w.0, w.1, w.2);
                }
            }
            Ok(if report.waiting.iter().any(|w| w.2 == "person") { exit::WAITING_ON_PERSON } else { exit::SUCCESS })
        }
        Cmd::Run { item } => {
            let cfg = load_checked(&here)?;
            let journal = Journal::open(&cfg.journal_path())?;
            let _lock = take_product(&cfg, &journal, cli.json)?;
            let local = local::load()?;
            let quiet = cli.json;
            let out = drive::run_item(&cfg, &local, &journal, item, &mut |m| {
                if !quiet {
                    eprintln!("{m}");
                }
            })?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "run": out}));
            } else {
                println!("{}: {} after {} attempt(s): {}", out.item, out.outcome, out.attempts, out.reason);
                if let Some(b) = &out.branch {
                    println!("branch    {b}  (base {}, commit {})", &out.base[..12], out.commit.as_deref().map(|c| &c[..12]).unwrap_or(""));
                }
                for c in &out.checks {
                    println!("check     {}: {}", c.check, c.verdict);
                }
                let usage: Vec<String> = out.usage.iter().map(|u| format!("{}={}", u.unit, u.value.map(|v| format!("{v}")).unwrap_or_else(|| "unknown".into()))).collect();
                println!("usage     {}", usage.join(", "));
            }
            hobsmith::workspace::sweep(&cfg);
            if let Some(event) = hobsmith::notify::event_of(&out.outcome) {
                let detail = out.branch.clone().map(|b| format!("passed; review branch {b}")).unwrap_or(out.reason.clone());
                hobsmith::notify::alarm(&local, &cfg.project.product.name, event, &out.item, &detail);
            }
            Ok(match out.outcome.as_str() {
                "passed" | "dropped" | "replanned" | "rewritten" | "paused" => exit::SUCCESS,
                "waiting" | "waiting_owner" | "blocked" | "exhausted" | "stopped_early" | "budget" => exit::WAITING_ON_PERSON,
                _ => exit::FAILED,
            })
        }
        Cmd::Status { content: true, .. } => {
            let cfg = load_checked(&here)?;
            let journal = hobsmith::journal::Journal::open(&cfg.journal_path())?;
            let counts = journal.content_counts()?;
            if cli.json {
                let rows: Vec<_> = counts.iter().map(|(k, n, v, visits, by)| json!({"kind": k, "node": n, "variant": v, "visits": visits, "verdicts": by.iter().map(|(v, c)| (v.clone(), *c)).collect::<std::collections::BTreeMap<_, _>>()})).collect();
                println!("{}", json!({"shape": SHAPE, "content": rows}));
            } else if counts.is_empty() {
                println!("no agent node has run under a workflow yet");
            } else {
                for (k, n, v, visits, by) in &counts {
                    let by: Vec<String> = by.iter().map(|(v, c)| format!("{v} {c}")).collect();
                    println!("{k:<12} {n:<12} {v:<14} {visits:>4} visit(s): {}", by.join(", "));
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Status { usage: true, days, .. } => {
            let cfg = load_checked(&here)?;
            let rows = Journal::open(&cfg.journal_path())?.used(*days)?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "days": days, "usage": rows}));
                return Ok(exit::SUCCESS);
            }
            if rows.is_empty() {
                println!("no attempt has ended{}", days.map(|d| format!(" in the last {d} day(s)")).unwrap_or_default());
                return Ok(exit::SUCCESS);
            }
            let mut all = hobsmith::journal::Used::default();
            for part in rows.chunk_by(|a, b| (&a.profile, &a.model) == (&b.profile, &b.model)) {
                let mut sum = hobsmith::journal::Used::default();
                part.iter().for_each(|r| sum.add(r));
                println!("{} ({}): {}", part[0].profile, part[0].model, sum.words());
                for r in part.iter().filter(|_| part.len() > 1) {
                    println!("    {}: {}", r.kind, r.words());
                }
                all.add(&sum);
            }
            println!("all: {}", all.words());
            println!("\nCost is what the agent's program says; with a subscription it is no bill. Tokens are without those from a cache.");
            Ok(exit::SUCCESS)
        }
        Cmd::Status { alarm, .. } => {
            let cfg = load_checked(&here)?;
            let local = local::load()?;
            let now = hobsmith::lock::epoch_now();
            let beat: Option<serde_json::Value> = std::fs::read_to_string(hobsmith::lock::heartbeat_path(&cfg)).ok().and_then(|t| serde_json::from_str(&t).ok());
            let pid = beat.as_ref().and_then(|b| b["pid"].as_u64()).unwrap_or(0) as u32;
            let alive = pid != 0 && hobsmith::lock::hobsmith_alive(pid);
            let age = beat.as_ref().and_then(|b| b["at"].as_u64()).map(|at| now.saturating_sub(at));
            let mut stalled = Vec::new();
            let mut runs = Vec::new();
            if alive {
                if let Some(a) = age.filter(|a| *a > 120) {
                    stalled.push(format!("its heartbeat is {a} s old"));
                }
                for r in beat.as_ref().and_then(|b| b["runs"].as_array()).into_iter().flatten() {
                    let item = r["item"].as_str().unwrap_or_default().to_string();
                    let profile = r["profile"].as_str().unwrap_or_default();
                    let elapsed = now.saturating_sub(r["started"].as_u64().unwrap_or(now));
                    if let Some(p) = cfg.profiles.profile.get(profile) {
                        let limit = hobsmith::config::parse_duration(&p.attempt_time).map(|d| d.as_secs()).unwrap_or(3600) * p.attempts as u64 + 600;
                        if elapsed > limit {
                            stalled.push(format!("{item} has run {} min, more than its limit of {} min", elapsed / 60, limit / 60));
                        }
                    }
                    runs.push((item, profile.to_string(), elapsed, r["node"].as_str().map(str::to_string)));
                }
            }
            let mut client = model::ModelClient::start(&cfg.model_dir())?;
            let waiting: Vec<(String, String)> = drive::actions(&cfg, &mut client)?
                .into_iter()
                .filter_map(|a| match a {
                    hobsmith::decide::Action::NotReady { item, reason, whose_turn } if whose_turn == "person" => Some((item, reason)),
                    _ => None,
                })
                .collect();
            let journal = Journal::open(&cfg.journal_path())?;
            let reviews = drive::review_records(&cfg, &journal, &mut client)?;
            let health = hobsmith::results::health(&cfg);
            if *alarm && !stalled.is_empty() {
                hobsmith::notify::alarm(&local, &cfg.project.product.name, "stalled", "", &format!("the driving process {pid} is stalled: {}", stalled.join("; ")));
            }
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "status": {"driver": alive.then_some(pid), "heartbeat_age": age, "runs": runs, "stalled": stalled, "waiting_on_person": waiting, "reviews": reviews, "health": health, "broken_checks": hobsmith::broken::known(&cfg)}}));
            } else {
                if alive {
                    println!("driver    process {pid}, heartbeat {} s ago", age.unwrap_or(0));
                } else {
                    println!("driver    none running");
                }
                for (item, profile, elapsed, node) in &runs {
                    let at = node.as_ref().map(|n| format!(", at `{n}`")).unwrap_or_default();
                    println!("running   {item}  ({profile}, {} min{at})", elapsed / 60);
                }
                match control::mode(&cfg) {
                    Some(control::Mode::Pause) => println!("paused    `hobsmith resume` goes on"),
                    Some(control::Mode::Stop) => println!("stopping  after the current step"),
                    None => {}
                }
                for w in hobsmith::walk::Walk::kept(&cfg).iter().filter(|w| !runs.iter().any(|r| r.0 == w.item)) {
                    println!("kept      {}  its next run goes on from {}", w.item, w.current.as_deref().map(|c| &c[..c.len().min(12)]).unwrap_or_default());
                }
                for s in &stalled {
                    println!("STALLED   {s}");
                }
                for (check, at) in &hobsmith::broken::known(&cfg) {
                    println!("BROKEN    check `{check}` fails on the product's branch itself (seen at {}); it protects no result", &at[..at.len().min(12)]);
                }
                for (item, reason) in &waiting {
                    println!("person    {item}  {reason}");
                }
                for r in &reviews {
                    let missed = if r.missed.is_empty() { String::new() } else { format!(" ({})", r.missed.join(", ")) };
                    println!("review    {}: {} passed, {} sent back, {} to the owner; {} missed{missed}", r.kind, r.pass, r.revise, r.owner, r.missed.len());
                }
                for l in health.lines() {
                    println!("{l}");
                }
            }
            Ok(if !stalled.is_empty() { exit::FAILED } else if !waiting.is_empty() { exit::WAITING_ON_PERSON } else { exit::SUCCESS })
        }
        Cmd::Watch { once, from, item, serve, page } => {
            let (once, from, item, serve, page) = (*once, *from, item.clone(), serve.clone(), page.clone());
            let cfg = load_checked(&here)?;
            if let Some(addr) = serve {
                hobsmith::serve::serve(&cfg, &addr, page.as_deref())?;
                return Ok(exit::SUCCESS);
            }
            let path = hobsmith::watch::events_path(&cfg);
            let keep = |e: &serde_json::Value| item.as_deref().is_none_or(|i| e["item"].as_str() == Some(i));
            if cli.json {
                let start = match from {
                    Some(f) => {
                        for e in hobsmith::events::read_from(&path, f)?.iter().filter(|e| keep(e)) {
                            println!("{e}");
                        }
                        hobsmith::events::read_from(&path, f)?.last().and_then(|e| e["seq"].as_u64()).unwrap_or(f)
                    }
                    None => {
                        let f = hobsmith::watch::fold(&cfg)?;
                        let next = next_actions(&cfg).ok();
                        println!("{}", hobsmith::watch::snapshot(&cfg, &f, next));
                        f.seq
                    }
                };
                if once {
                    return Ok(exit::SUCCESS);
                }
                let mut follow = hobsmith::events::Follower::new(&path, start);
                loop {
                    for e in follow.poll()?.iter().filter(|e| keep(e)) {
                        println!("{e}");
                    }
                    use std::io::Write;
                    std::io::stdout().flush()?;
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            }
            let mut f = hobsmith::watch::fold(&cfg)?;
            let mut follow = hobsmith::events::Follower::new(&path, f.seq);
            loop {
                let snap = hobsmith::watch::snapshot(&cfg, &f, None);
                let text = hobsmith::watch::render_text(&snap, &f);
                if once {
                    print!("{text}");
                    return Ok(exit::SUCCESS);
                }
                print!("\x1b[H\x1b[2J{text}");
                use std::io::Write;
                std::io::stdout().flush()?;
                for _ in 0..4 {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    for e in follow.poll()? {
                        f.apply(&e);
                    }
                }
            }
        }
        Cmd::Skills => {
            let cfg = load_checked(&here)?;
            let w = hobsmith::worth::of(&cfg, &Journal::open(&cfg.journal_path())?)?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "worth": w}));
                return Ok(exit::SUCCESS);
            }
            println!("all       {}", w.all.words());
            for s in &w.skills {
                if s.to_authors + s.to_judges == 0 {
                    println!("NEVER     {}  was in no brief of a work item yet (those of planning and of questions are not counted)", s.name);
                    continue;
                }
                let made = if s.to_authors == 0 { "for judges alone".into() } else { s.made_with.words() };
                println!("skill     {}  in {} brief(s) of authors and {} of judges; {made}", s.name, s.to_authors, s.to_judges);
                for (l, c) in &s.lessons {
                    println!("  lesson  {}: {}", l.chars().take(70).collect::<String>().trim_end(), c.words());
                }
            }
            for (step, v) in &w.variants {
                for (name, c) in v {
                    println!("variant   {step}, {name}: {}", c.words());
                }
            }
            println!("\nThis counts and names no cause: a skill for hard work goes with more work that is done again.");
            Ok(exit::SUCCESS)
        }
        Cmd::Brief { item, step } => {
            let cfg = load_checked(&here)?;
            let journal = Journal::open(&cfg.journal_path())?;
            let p = hobsmith::run::preview(&cfg, &local::load()?, &journal, item, step.as_deref())?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "brief": p}));
                return Ok(exit::SUCCESS);
            }
            print!("{}", p.explained());
            println!("\n{}\n{}", "-".repeat(72), p.brief.trim_end());
            Ok(exit::SUCCESS)
        }
        Cmd::Log { item, follow } => {
            let follow = *follow;
            let cfg = load_checked(&here)?;
            let path = hobsmith::watch::events_path(&cfg);
            let show = |e: &serde_json::Value| {
                if e["item"].as_str() != Some(item.as_str()) {
                    return;
                }
                if cli.json {
                    if e["type"] == "agent" {
                        println!("{e}");
                    }
                } else if e["type"] == "attempt_start" {
                    println!("── {} {} with {} ({})", e["role"].as_str().unwrap_or(""), e["attempt"], e["profile"].as_str().unwrap_or(""), e["model"].as_str().unwrap_or(""));
                } else if e["type"] == "agent"
                    && let Some(l) = hobsmith::watch::log_line(e)
                {
                    println!("{l}");
                }
            };
            let all = hobsmith::events::read_from(&path, 0)?;
            all.iter().for_each(show);
            if follow {
                let mut f = hobsmith::events::Follower::new(&path, all.last().and_then(|e| e["seq"].as_u64()).unwrap_or(0));
                loop {
                    f.poll()?.iter().for_each(show);
                    use std::io::Write;
                    std::io::stdout().flush()?;
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::History { item } => {
            let cfg = load_checked(&here)?;
            let events: Vec<serde_json::Value> = hobsmith::events::read_from(&hobsmith::watch::events_path(&cfg), 0)?.into_iter().filter(|e| e["item"].as_str() == Some(item.as_str())).collect();
            let findings = hobsmith::journal::Journal::open(&cfg.journal_path())?.last_findings(item)?;
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "item": item, "events": events, "findings": findings}));
            } else if events.is_empty() {
                println!("no events of {item} yet (the stream starts with the first run after ADR-SMT-030)");
            } else {
                events.iter().filter_map(hobsmith::watch::history_line).for_each(|l| println!("{l}"));
                if !findings.is_empty() {
                    println!("\nWhat its last review found:");
                    findings.iter().for_each(|f| println!("{}", drive::finding_line(f)));
                }
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Graph { kind } => {
            let root = find_root(&here)?;
            let cfg = Config::load(&root)?;
            let k = cfg.kinds.kind.get(kind).with_context(|| format!("kind `{kind}` is not defined"))?;
            let g = hobsmith::workflow::graph_of(&cfg, k).or_else(|| hobsmith::workflow::default_graph(&cfg, k)).with_context(|| format!("kind `{kind}` is planned, not driven; its graph is not written yet"))?;
            let own = k.workflow.is_some();
            if cli.json {
                let workflow = hobsmith::watch::graph_json(&cfg, kind).unwrap_or(serde_json::to_value(&g)?);
                println!("{}", json!({"shape": SHAPE, "kind": kind, "own": own, "workflow": workflow}));
            } else {
                if !own {
                    println!("# The graph of `{kind}` built from its `step`, `gate` and `review` settings.");
                    println!("# Put it under [kind.{kind}.workflow] in hobsmith/kinds.toml and remove those settings.");
                }
                let mut wrapper = toml::Table::new();
                let mut k = toml::Table::new();
                let mut w = toml::Table::new();
                w.insert("workflow".into(), toml::Value::try_from(&g)?);
                k.insert(kind.clone(), toml::Value::Table(w));
                wrapper.insert("kind".into(), toml::Value::Table(k));
                print!("{}", toml::to_string(&wrapper)?);
            }
            Ok(exit::SUCCESS)
        }
        Cmd::Check => {
            let root = find_root(&here)?;
            let cfg = Config::load(&root)?;
            let mut tools = tools::check_required();
            // The tools the product's environments need (`requires` of components.toml).
            for env in cfg.components.environment.values() {
                for (name, req) in &env.requires {
                    if !tools.iter().any(|t| &t.name == name) {
                        tools.push(tools::check(name, req.trim_start_matches(|c: char| !c.is_ascii_digit())));
                    }
                }
            }
            let mut problems = cfg.problems();
            // Of this machine and not of the files: said here, before the first run fails of it.
            let in_bwrap = |p: &config::Profile| cfg.profiles.containment.get(&p.containment).is_some_and(|c| c.sandbox == "bwrap");
            if cfg.profiles.profile.values().any(in_bwrap) && !sandbox::bwrap_works() {
                problems.push(config::Problem { file: "hobsmith/profiles.toml".into(), message: "a profile runs in the sandbox `bwrap`, and that does not work on this machine: install bubblewrap; on Ubuntu, it also needs an AppArmor profile that grants `userns` to /usr/bin/bwrap. Or set sandbox = \"none\": the agents can then do whatever you can do here".into() });
            }
            for (name, _) in cfg.components.environment.iter().filter(|(_, e)| e.confined && !hobsmith::confine::works()) {
                problems.push(config::Problem { file: "hobsmith/components.toml".into(), message: format!("the checks of environment `{name}` run confined, and that does not work on this machine: it needs Linux 6.7 or newer with Landlock. None of them would run") });
            }
            let mut agents = std::collections::BTreeMap::new();
            for (name, p) in &cfg.profiles.profile {
                if cfg.profiles.ecosystem.get(&p.ecosystem).is_some_and(|e| e.program.is_none()) && let Ok((adapter, program)) = drive::adapter_for(&cfg, name) {
                    agents.insert(program, adapter.name());
                }
            }
            for (program, agent) in agents.iter().filter(|(p, _)| !config::program_found(std::path::Path::new(p.as_str()))) {
                problems.push(config::Problem { file: "hobsmith/profiles.toml".into(), message: format!("the agent {agent} is not here: no program `{program}`; install it, or say where it is with `program` in its [ecosystem]") });
            }
            if std::env::var_os(hobsmith::sandbox::AGENT_ENV).is_none()
                && let Some(why) = hobsmith::own::taken(&cfg)
            {
                problems.push(config::Problem { file: "hobsmith/project.toml".into(), message: why });
            }
            let warnings = cfg.warnings();
            let ok = problems.is_empty() && tools.iter().all(|t| t.ok);
            if cli.json {
                println!("{}", json!({"shape": SHAPE, "root": root, "tools": tools, "problems": problems, "warnings": warnings, "ok": ok}));
            } else {
                println!("top-level repository: {}", root.display());
                for t in &tools {
                    let found = t.found.as_deref().unwrap_or("not found");
                    println!("{}  {} {} (need >= {})", if t.ok { "ok  " } else { "FAIL" }, t.name, found, t.required);
                }
                for p in &problems {
                    println!("FAIL  {}: {}", p.file, p.message);
                }
                for p in &warnings {
                    println!("warn  {}: {}", p.file, p.message);
                }
                if ok {
                    println!("configuration ok");
                }
            }
            Ok(if ok { exit::SUCCESS } else { exit::FAILED })
        }
    }
}

fn say_done(cli: &Cli, ok: bool, text: &str) {
    if cli.json {
        println!("{}", json!({"shape": SHAPE, "ok": ok, "text": text}));
    } else if ok {
        println!("{text}");
    } else {
        eprintln!("hobsmith: {text}");
    }
}

/// Carry out a decision of the owner's: here when no Hobsmith process works on the product, else
/// through the inbox of the one that does.
fn decide_now(cli: &Cli, here: &std::path::Path, by: &Option<String>, decision: impl Fn(String) -> control::Decision) -> Result<i32> {
    control::refuse_agents()?;
    let cfg = load_checked(here)?;
    let by = match by {
        Some(b) => b.clone(),
        None => hobsmith::workspace::git(&cfg.root, &["config", "user.name"]).context("who decides? give --by <name>, or set git's user.name")?,
    };
    let d = decision(by);
    let r = control::decide(&cfg, &d, std::time::Duration::from_secs(60))?;
    say_done(cli, r.ok, &r.text);
    Ok(if r.ok { exit::SUCCESS } else { exit::FAILED })
}

/// Become the one Hobsmith process of the product (ADR-SMT-022): take its lock, stop agents with
/// Hobsmith on a signal, and release what an earlier process left claimed.
fn take_product(cfg: &Config, journal: &Journal, quiet: bool) -> Result<hobsmith::lock::DriverLock> {
    if hobsmith::workspace::git(&cfg.root, &["rev-parse", "--verify", "-q", "HEAD"]).is_err() {
        anyhow::bail!("this repository has no commit yet, and agents begin from one: `git add -A && git commit -m Begin`, then try again");
    }
    // An old program would fail later, and with words of its own (REQ-SMT-035).
    let tools = tools::check_required();
    if let Some(t) = tools.iter().find(|t| !t.ok) {
        let found = t.found.as_ref().map_or_else(|| "it is not here".into(), |v| format!("{v} is here"));
        anyhow::bail!("Hobsmith needs {} {} or newer, and {found}: nothing was started. `hobsmith guide setup` says how to get it", t.name, t.required);
    }
    let lock = hobsmith::lock::acquire(cfg)?;
    let versions: std::collections::BTreeMap<&str, &str> = tools.iter().filter_map(|t| Some((t.name.as_str(), t.found.as_deref()?))).chain([("hobsmith", env!("CARGO_PKG_VERSION"))]).collect();
    journal.event("work_start", None, json!({"versions": versions}));
    hobsmith::lock::stop_agents_with_hobsmith();
    hobsmith::lock::keep_heartbeat(cfg);
    let mut client = model::ModelClient::start(&cfg.model_dir())?;
    for d in drive::release_stale_claims(cfg, &mut client, journal)? {
        if !quiet {
            eprintln!("released  {d} (an earlier run had stopped without releasing it)");
        }
    }
    Ok(lock)
}

fn find_root(here: &std::path::Path) -> Result<PathBuf> {
    repo::find_root(here).with_context(|| {
        format!("no top-level repository at or above {} (no {}); run `hobsmith init`", here.display(), repo::MARKER)
    })
}

fn load_checked(here: &std::path::Path) -> Result<Config> {
    let root = find_root(here)?;
    let cfg = Config::load(&root)?;
    let problems = cfg.problems();
    if !problems.is_empty() {
        anyhow::bail!("the configuration has {} problem(s), the first in {}: {}; run `hobsmith check`", problems.len(), problems[0].file, problems[0].message);
    }
    if std::env::var_os(hobsmith::sandbox::AGENT_ENV).is_none()
        && let Some(aside) = hobsmith::own::claim(&cfg)?
    {
        eprintln!("{aside}");
    }
    Ok(cfg)
}

fn or_none(v: &[String]) -> String {
    if v.is_empty() { "none".into() } else { v.join(", ") }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_help_names_every_command_once() {
        let cmd = super::command();
        let mut there: Vec<&str> = cmd.get_subcommands().filter(|c| !c.is_hide_set()).map(|c| c.get_name()).collect();
        let mut named: Vec<&str> = super::GROUPS.iter().flat_map(|(_, n)| n.iter().copied()).collect();
        there.sort();
        named.sort();
        assert_eq!(there, named);
        for c in cmd.get_subcommands().filter(|c| !c.is_hide_set()) {
            let about = c.get_about().map(|a| a.to_string()).unwrap_or_default();
            assert!(!about.is_empty() && about.len() <= 90, "one short line for `{}`: {about}", c.get_name());
        }
    }
}
