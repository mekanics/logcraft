pub mod agents;
pub mod bundle;
pub mod check;
pub mod gen;
pub mod init;
pub mod list;
pub mod status;
pub mod version;

/// How a command renders the result it has already computed.
///
/// `markdown` is an alias of `text`: bundle's human output is the markdown
/// section, and existing `--format markdown` invocations keep working.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    #[default]
    #[value(alias = "markdown")]
    Text,
    Json,
}
