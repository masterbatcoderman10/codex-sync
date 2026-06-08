use anyhow::Result;
use clap::{Args, Parser, Subcommand};
use codex_sync::config::ConfigManager;
use codex_sync::filter::FilterConfig;
use codex_sync::logger;
use codex_sync::onboarding;
use codex_sync::sync::{
    init_sync_repo, pull_history, push_history, show_status, sync_bidirectional,
};
use colored::Colorize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "codex-sync")]
#[command(about = "Sync Codex local state across machines using git repositories")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Init(InitArgs),
    Push(PushArgs),
    Pull,
    Sync(PushArgs),
    Status,
    Config(ConfigArgs),
}

#[derive(Args, Clone)]
struct InitArgs {
    #[arg(short, long)]
    local: Option<PathBuf>,
}

#[derive(Args, Clone)]
struct PushArgs {
    #[arg(short, long)]
    message: Option<String>,
}

#[derive(Args, Clone)]
struct ConfigArgs {
    #[arg(long)]
    show: bool,
    #[arg(long)]
    sync_history: Option<bool>,
    #[arg(long)]
    sync_goals: Option<bool>,
    #[arg(long)]
    sync_attachments: Option<bool>,
    #[arg(long)]
    sync_subdirectory: Option<String>,
}

fn main() {
    logger::init(false);
    if let Err(err) = run() {
        eprintln!("{} {err}", "error:".red().bold());
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Init(args)) => cmd_init(args),
        Some(Commands::Push(args)) => cmd_push(args),
        Some(Commands::Pull) => cmd_pull(),
        Some(Commands::Sync(args)) => cmd_sync(args),
        Some(Commands::Status) => cmd_status(),
        Some(Commands::Config(args)) => cmd_config(args),
        None => cmd_sync(PushArgs { message: None }),
    }
}

fn cmd_init(args: InitArgs) -> Result<()> {
    let filter = FilterConfig::load()?;
    let repo_path = match args.local {
        Some(path) => path,
        None => ConfigManager::default_repo_dir()?,
    };
    init_sync_repo(&repo_path, &filter)?;
    Ok(())
}

fn cmd_push(args: PushArgs) -> Result<()> {
    onboarding::ensure_initialized(push_history(args.message.as_deref()).map(|_| ()))
}

fn cmd_pull() -> Result<()> {
    onboarding::ensure_initialized(pull_history().map(|_| ()))
}

fn cmd_sync(args: PushArgs) -> Result<()> {
    onboarding::ensure_initialized(sync_bidirectional(args.message.as_deref()))
}

fn cmd_status() -> Result<()> {
    let status = onboarding::ensure_initialized(show_status())?;
    println!(
        "{} {}",
        "Codex root:".cyan().bold(),
        status.codex_path.display()
    );
    println!(
        "{} {}",
        "Repo data:".cyan().bold(),
        status.repo_path.display()
    );
    println!("{} {}", "Local assets:".cyan().bold(), status.local_assets);
    println!("{} {}", "Repo assets:".cyan().bold(), status.repo_assets);
    Ok(())
}

fn cmd_config(args: ConfigArgs) -> Result<()> {
    let mut config = FilterConfig::load()?;
    let mut changed = false;

    if let Some(value) = args.sync_history {
        config.sync_history = value;
        changed = true;
    }
    if let Some(value) = args.sync_goals {
        config.sync_goals = value;
        changed = true;
    }
    if let Some(value) = args.sync_attachments {
        config.sync_attachments = value;
        changed = true;
    }
    if let Some(value) = args.sync_subdirectory {
        config.sync_subdirectory = value;
        changed = true;
    }

    if changed {
        config.save()?;
        println!("{}", "Updated config".green().bold());
    }

    if args.show || !changed {
        println!("{}", toml::to_string_pretty(&config)?);
    }

    Ok(())
}
