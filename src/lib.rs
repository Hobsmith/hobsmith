//! Hobsmith: a deterministic orchestrator that plans and drives AI agents against a product's
//! Syscribe model. See the model in `model/` for requirements and decisions.

pub mod acceptance;
pub mod agent;
pub mod agents;
pub mod complete;
pub mod config;
pub mod confine;
pub mod control;
pub mod decide;
pub mod events;
pub mod flow;
pub mod formerly;
pub mod gaps;
pub mod guide;
pub mod health;
pub mod schedule;
pub mod serve;
pub mod watch;
pub mod drive;
pub mod brief;
pub mod broken;
pub mod bridge;
pub mod ids;
pub mod init;
pub mod journal;
pub mod live;
pub mod local;
pub mod lock;
pub mod merge;
pub mod message;
pub mod mistakes;
pub mod model;
pub mod notify;
pub mod own;
pub mod outer;
pub mod plan;
pub mod plant;
pub mod plugin;
pub mod priority;
pub mod repo;
pub mod results;
pub mod road;
pub mod run;
pub mod sandbox;
pub mod skills;
pub mod sources;
pub mod task;
pub mod tools;
pub mod trial;
pub mod trust;
pub mod walk;
pub mod web;
pub mod workflow;
pub mod workspace;
pub mod worth;

/// Exit statuses, as documented (ADR-SMT-020, REQ-SMT-041).
pub mod exit {
    pub const SUCCESS: i32 = 0;
    pub const FAILED: i32 = 1;
    pub const WAITING_ON_PERSON: i32 = 2;
    pub const HOBSMITH_ERROR: i32 = 3;
}
