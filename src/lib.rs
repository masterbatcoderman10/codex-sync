pub mod config;
pub mod filter;
pub mod logger;
pub mod onboarding;
pub mod parser;
pub mod sync;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbosityLevel {
    Quiet,
    Normal,
    Verbose,
}
