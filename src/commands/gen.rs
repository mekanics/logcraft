use std::path::Path;

use dialoguer::{Input, Select};

use crate::config::load_config;
use crate::entry::{resolve_default_bump, resolve_omit, save_entry, BumpLevel, Entry, EntryType};
use crate::error::ChangelogError;
use crate::git;

pub struct GenArgs {
    pub title: Option<String>,
    pub entry_type: Option<EntryType>,
    pub bump: Option<BumpLevel>,
    pub author: Option<String>,
    pub issue: Option<String>,
}

pub fn run(args: GenArgs) -> Result<(), ChangelogError> {
    let config = load_config()?;

    // Detect issue ref
    let issue_ref = if let Some(issue) = args.issue {
        Some(issue)
    } else {
        git::current_branch()
            .ok()
            .and_then(|branch| git::detect_issue_ref(&branch))
    };

    // Detect author
    let author = if let Some(a) = args.author {
        a
    } else if let Some(a) = config.default_author.clone() {
        a
    } else {
        git::git_author().unwrap_or_else(|_| {
            Input::new()
                .with_prompt("Author")
                .interact_text()
                .unwrap_or_default()
        })
    };

    // Prompt for missing title
    let title = if let Some(t) = args.title {
        t
    } else {
        Input::new()
            .with_prompt("Title")
            .interact_text()
            .map_err(|e| ChangelogError::Io(std::io::Error::other(e.to_string())))?
    };

    // Prompt for missing type — derived from type_definitions keys or built-in fallback
    let entry_type = if let Some(t) = args.entry_type {
        t
    } else {
        let type_options = config.prompt_types();
        let selection = Select::new()
            .with_prompt("Type")
            .items(&type_options)
            .default(0)
            .interact()
            .map_err(|e| ChangelogError::Io(std::io::Error::other(e.to_string())))?;
        let selected = type_options[selection].parse::<EntryType>().unwrap();

        // Warn if the selected type is omitted from CHANGELOG
        if resolve_omit(&selected, &config) {
            eprintln!(
                "Note: entries of type '{}' are omitted from the CHANGELOG but still affect version bumping.",
                type_options[selection]
            );
        }

        selected
    };

    // Determine bump — use arg, or smart default from type_definitions / built-in
    let bump = if let Some(b) = args.bump {
        b
    } else {
        let default_bump = resolve_default_bump(&entry_type, &config);
        let bump_options = ["patch", "minor", "major"];
        let default_idx = match default_bump {
            BumpLevel::Patch => 0,
            BumpLevel::Minor => 1,
            BumpLevel::Major => 2,
        };
        let selection = Select::new()
            .with_prompt("Bump level")
            .items(&bump_options)
            .default(default_idx)
            .interact()
            .map_err(|e| ChangelogError::Io(std::io::Error::other(e.to_string())))?;
        match selection {
            0 => BumpLevel::Patch,
            1 => BumpLevel::Minor,
            _ => BumpLevel::Major,
        }
    };

    let entry = Entry {
        title,
        entry_type,
        bump,
        author,
        issue_ref,
    };

    let unreleased_dir = Path::new(&config.unreleased_dir);
    let path = save_entry(unreleased_dir, &entry)?;
    println!("Created {}", path.display());

    Ok(())
}
