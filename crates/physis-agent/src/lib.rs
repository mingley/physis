//! # physis-agent
//!
//! The lab: a bag of theories, an append-only journal, and a protocol
//! agents use to observe, turn knobs, and run experiments.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bulk;
pub mod bundle;
pub mod campaign;
pub mod conditions;
pub mod coordinator;
pub mod design;
pub mod journal;
pub mod lab;
pub mod protocol;
pub mod replay;
pub mod report;
pub mod role;
pub mod search;

pub use journal::{Journal, JournalEvent};
pub use lab::Lab;
pub use protocol::{Command, Response};
pub use replay::{replay_journal, ReplayReport, ReplayStep};
pub use role::{ResearchBudget, Role};
