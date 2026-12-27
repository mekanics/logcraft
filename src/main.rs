mod check;
mod commands;
mod config;
mod entry;
mod error;
mod format;
mod git;
mod release;
mod schema;
mod semver;
mod version_file;

use clap::{Parser, Subcommand};
use commands::agents::AgentsArgs;
use commands::bundle::BundleArgs;
use commands::check::CheckArgs;
use commands::gen::GenArgs;
use commands::OutputFormat;
use entry::{BumpLevel, EntryType};
use semver::PreTag;
use std::process;

#[derive(Parser)]
#[command(
    name = "logcraft",
    about = "Conflict-free changelog management CLI",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize changelog configuration and directories
    Init,

    /// Generate a new changelog entry
    Gen {
        /// Entry title
        #[arg(long)]
        title: Option<String>,

        /// Entry type (feat, fix, chore, docs, breaking)
        #[arg(long, value_name = "TYPE")]
        r#type: Option<String>,

        /// Bump level (patch, minor, major)
        #[arg(long, value_parser = parse_bump)]
        bump: Option<BumpLevel>,

        /// Author name
        #[arg(long, value_parser = parse_author)]
        author: Option<String>,

        /// Issue reference (e.g. "#123" or "PROJ-101")
        #[arg(long)]
        issue: Option<String>,
    },

    /// List unreleased changelog entries
    List {
        /// Output format (text or json)
        #[arg(long, value_enum, default_value_t)]
        format: OutputFormat,
    },

    /// Show status summary of unreleased entries
    Status {
        /// Output format (text or json)
        #[arg(long, value_enum, default_value_t)]
        format: OutputFormat,
    },

    /// Print the next version string (CI-friendly)
    Version {
        /// Output format (text or json)
        #[arg(long, value_enum, default_value_t)]
        format: OutputFormat,

        /// Compute a prerelease version with this identifier (e.g. rc)
        #[arg(long, value_name = "ID", value_parser = parse_pre)]
        pre: Option<PreTag>,
    },

    /// Check that entries are valid and that a change needing one has one
    Check {
        /// Compare HEAD with this base ref (e.g. origin/main) and require an entry for
        /// changes matching entry_required.paths
        #[arg(long, value_name = "REF")]
        base: Option<String>,

        /// Skip the entry-required rule (entries are still validated)
        #[arg(long, requires = "base")]
        allow_missing: bool,

        /// Output format (text or json)
        #[arg(long, value_enum, default_value_t)]
        format: OutputFormat,
    },

    /// Print this project's changelog instructions for AGENTS.md as Markdown
    Agents {
        /// How to invoke logcraft in the printed commands (e.g. "pnpm exec logcraft", "cargo run --")
        #[arg(long, default_value = "logcraft", value_parser = parse_command)]
        command: String,

        /// Base ref for the printed `check --base` command
        #[arg(long, value_name = "REF", default_value = "origin/main", value_parser = parse_base)]
        base: String,
    },

    /// Bundle unreleased entries into the changelog file
    Bundle {
        /// Target version (auto-calculated if omitted)
        version: Option<String>,

        /// Bundle a prerelease with this identifier (e.g. rc); its entries move to .changelogs/prerelease/
        #[arg(long, value_name = "ID", value_parser = parse_pre, conflicts_with = "version")]
        pre: Option<PreTag>,

        /// Print output only, make no file changes
        #[arg(long)]
        dry_run: bool,

        /// Keep entry files after bundling (don't delete them)
        #[arg(long)]
        keep: bool,

        /// Output format (text or json)
        #[arg(long, value_enum, default_value_t)]
        format: OutputFormat,
    },
}

fn parse_author(s: &str) -> Result<String, String> {
    entry::non_blank(s).ok_or_else(|| "author cannot be empty".into())
}

fn parse_command(s: &str) -> Result<String, String> {
    entry::non_blank(s).ok_or_else(|| "--command cannot be empty".into())
}

fn parse_base(s: &str) -> Result<String, String> {
    entry::non_blank(s).ok_or_else(|| "--base cannot be empty".into())
}

fn parse_pre(s: &str) -> Result<PreTag, String> {
    s.parse()
}

fn parse_bump(s: &str) -> Result<BumpLevel, String> {
    match s.to_lowercase().as_str() {
        "patch" => Ok(BumpLevel::Patch),
        "minor" => Ok(BumpLevel::Minor),
        "major" => Ok(BumpLevel::Major),
        other => Err(format!(
            "Invalid bump level: '{}'. Use patch, minor, or major.",
            other
        )),
    }
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init => commands::init::run(),

        Commands::Gen {
            title,
            r#type,
            bump,
            author,
            issue,
        } => {
            let entry_type = r#type.map(|t| t.parse::<EntryType>().unwrap());
            commands::gen::run(GenArgs {
                title,
                entry_type,
                bump,
                author,
                issue,
            })
        }

        Commands::List { format } => commands::list::run(format),

        Commands::Status { format } => commands::status::run(format),

        Commands::Version { format, pre } => commands::version::run(format, pre),

        Commands::Check {
            base,
            allow_missing,
            format,
        } => commands::check::run(CheckArgs {
            base,
            allow_missing,
            format,
        }),

        Commands::Agents { command, base } => commands::agents::run(AgentsArgs { command, base }),

        Commands::Bundle {
            version,
            pre,
            dry_run,
            keep,
            format,
        } => commands::bundle::run(BundleArgs {
            version,
            pre,
            dry_run,
            keep,
            format,
        }),
    };

    if let Err(e) = result {
        if !e.already_reported() {
            eprintln!("Error: {}", e);
        }
        process::exit(e.exit_code());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_cli_name_matches_installed_binary() {
        assert_eq!(
            Cli::command().get_name(),
            "logcraft",
            "the name in --help output must match the binary users invoke"
        );
    }
}
