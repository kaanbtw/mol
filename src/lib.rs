//! mol grades 42 Piscine C modules on the local machine.

pub mod cache;
pub mod catalog_gen;
pub mod cc;
pub mod cli;
pub mod detect;
pub mod exec;
pub mod grade;
pub mod lang;
pub mod leaks;
pub mod model;
pub mod norm;
pub mod progress;
pub mod render;
pub mod support;
pub mod update;
pub mod util;

pub use grade::grade;
pub use model::GradeOpts;
