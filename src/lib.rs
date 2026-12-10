//! Finds directories by name and deletes them to reclaim disk space.
//!
//! This library exists to serve the `fclean` command. Its interface is
//! internal and may change in any release.
//!
//! A [`Plan`] is built from [`Options`] and deletes nothing; [`Plan::apply`]
//! carries it out.

mod error;
mod exclude;
mod measure;
mod plan;
mod select;

pub use error::{BroadRoot, Error};
pub use exclude::Excludes;
pub use plan::{Candidate, Options, Plan, Progress};
pub use select::{Target, Unreadable};
