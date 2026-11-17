use std::io::IsTerminal;
use std::path::Path;

use dialoguer::{Input, Select};

use crate::config::{load_config, Config, CHANGELOGS_DIR};
use crate::entry::{
    configured_default_bump, non_blank, resolve_default_bump, save_entry, BumpLevel, Entry,
    EntryType,
};
use crate::error::{ChangelogError, Flag, MissingFlags};
use crate::git;

pub trait Prompter {
    fn input(&mut self, prompt: &str) -> Result<String, ChangelogError>;
    fn input_optional(&mut self, prompt: &str) -> Result<String, ChangelogError>;
    fn select(
        &mut self,
        prompt: &str,
        items: &[String],
        default: usize,
    ) -> Result<usize, ChangelogError>;
}

struct TerminalPrompter;

impl Prompter for TerminalPrompter {
    fn input(&mut self, prompt: &str) -> Result<String, ChangelogError> {
        Input::new()
            .with_prompt(prompt)
            .interact_text()
            .map_err(|e| ChangelogError::Io(e.into()))
    }

    fn input_optional(&mut self, prompt: &str) -> Result<String, ChangelogError> {
        Input::new()
            .with_prompt(prompt)
            .allow_empty(true)
            .interact_text()
            .map_err(|e| ChangelogError::Io(e.into()))
    }

    fn select(
        &mut self,
        prompt: &str,
        items: &[String],
        default: usize,
    ) -> Result<usize, ChangelogError> {
        Select::new()
            .with_prompt(prompt)
            .items(items)
            .default(default)
            .interact()
            .map_err(|e| ChangelogError::Io(e.into()))
    }
}

pub enum Session<'a> {
    Interactive(&'a mut dyn Prompter),
    NoTerminal(&'static str),
}

pub struct GenArgs {
    pub title: Option<String>,
    pub entry_type: Option<EntryType>,
    pub bump: Option<BumpLevel>,
    pub author: Option<String>,
    pub issue: Option<String>,
}

pub fn run(args: GenArgs) -> Result<(), ChangelogError> {
    let mut prompter = TerminalPrompter;
    let session = if !std::io::stdin().is_terminal() {
        Session::NoTerminal("stdin")
    } else if !std::io::stderr().is_terminal() {
        Session::NoTerminal("stderr")
    } else {
        Session::Interactive(&mut prompter)
    };
    run_in(args, session)
}

fn run_in(args: GenArgs, mut session: Session) -> Result<(), ChangelogError> {
    let config = load_config()?;

    let issue_ref = if let Some(issue) = args.issue {
        Some(issue)
    } else {
        git::current_branch()
            .ok()
            .and_then(|branch| git::detect_issue_ref(&branch))
    };

    let mut missing: Vec<(Flag, String)> = Vec::new();

    let author = resolve_author(
        args.author,
        config.default_author.as_deref(),
        git::git_author,
        config.require_author,
        &mut session,
        &mut missing,
    )?;

    let title_from_flag = args.title.is_some();
    let title = if let Some(title) = args.title {
        title
    } else {
        match &mut session {
            Session::Interactive(prompter) => prompter.input("Title")?,
            Session::NoTerminal(_) => {
                missing.push((Flag::Title, "--title \"<TITLE>\"".into()));
                String::new()
            }
        }
    };

    let type_from_flag = args.entry_type.is_some();
    let type_options = config.prompt_types();
    let entry_type = if let Some(entry_type) = args.entry_type {
        entry_type
    } else {
        match &mut session {
            Session::Interactive(prompter) => {
                let selection = prompter.select("Type", &type_options, 0)?;
                type_options[selection].parse::<EntryType>().unwrap()
            }
            Session::NoTerminal(_) => {
                let hint = format!("--type {}", type_options.join("|"));
                missing.push((Flag::Type, hint));
                EntryType::Fix
            }
        }
    };

    let bump = if let Some(bump) = args.bump {
        bump
    } else {
        match &mut session {
            Session::NoTerminal(_) if type_from_flag => {
                match configured_default_bump(&entry_type, &config) {
                    Some(bump) => bump,
                    None => {
                        missing.push((Flag::Bump, "--bump patch|minor|major".into()));
                        BumpLevel::Patch
                    }
                }
            }
            // `--type` is missing, so `gen` already fails; the value is never written.
            Session::NoTerminal(_) => BumpLevel::Patch,
            Session::Interactive(prompter) => {
                // Flags for both title and type decide the bump (#97). Prompt only
                // when one of them was prompted, or the type has no default.
                if title_from_flag && type_from_flag {
                    if let Some(bump) = configured_default_bump(&entry_type, &config) {
                        bump
                    } else {
                        prompt_bump(*prompter, &entry_type, &config)?
                    }
                } else {
                    prompt_bump(*prompter, &entry_type, &config)?
                }
            }
        }
    };

    if let Session::NoTerminal(stream) = session {
        if !missing.is_empty() {
            return Err(ChangelogError::MissingFlags(MissingFlags {
                stream,
                flags: missing,
            }));
        }
    }

    let entry = Entry {
        title,
        entry_type,
        bump,
        author,
        issue_ref,
    };

    let path = save_entry(Path::new(CHANGELOGS_DIR), &entry)?;
    println!("Created {}", path.display());

    Ok(())
}

fn resolve_author(
    flag: Option<String>,
    default_author: Option<&str>,
    detect: impl FnOnce() -> Option<String>,
    require: bool,
    session: &mut Session,
    missing: &mut Vec<(Flag, String)>,
) -> Result<Option<String>, ChangelogError> {
    if let Some(name) = flag.as_deref().and_then(non_blank) {
        return Ok(Some(name));
    }
    if let Some(name) = default_author.and_then(non_blank) {
        return Ok(Some(name));
    }
    if let Some(name) = detect().and_then(|value| non_blank(&value)) {
        return Ok(Some(name));
    }

    match (require, session) {
        (false, Session::Interactive(prompter)) => {
            let answer = prompter.input_optional("Author (Enter to skip)")?;
            Ok(non_blank(&answer))
        }
        (false, Session::NoTerminal(_)) => Ok(None),
        (true, Session::Interactive(prompter)) => loop {
            let answer = prompter.input("Author")?;
            if let Some(name) = non_blank(&answer) {
                return Ok(Some(name));
            }
        },
        (true, Session::NoTerminal(_)) => {
            missing.push((Flag::Author, "--author \"<NAME>\"".into()));
            Ok(None)
        }
    }
}

fn prompt_bump(
    prompter: &mut dyn Prompter,
    entry_type: &EntryType,
    config: &Config,
) -> Result<BumpLevel, ChangelogError> {
    let default_bump = resolve_default_bump(entry_type, config);
    let bump_options = vec![
        "patch".to_string(),
        "minor".to_string(),
        "major".to_string(),
    ];
    let default_idx = match default_bump {
        BumpLevel::Patch => 0,
        BumpLevel::Minor => 1,
        BumpLevel::Major => 2,
    };
    let selection = prompter.select("Bump level", &bump_options, default_idx)?;
    Ok(match selection {
        0 => BumpLevel::Patch,
        1 => BumpLevel::Minor,
        _ => BumpLevel::Major,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::path::{Path, PathBuf};

    enum Scripted {
        Input(String),
        Select(usize),
    }

    struct RecordedPrompt {
        prompt: String,
        items: Vec<String>,
        default: usize,
    }

    struct FakePrompter {
        answers: Vec<Scripted>,
        prompts: Vec<RecordedPrompt>,
    }

    impl FakePrompter {
        fn new(answers: Vec<Scripted>) -> Self {
            Self {
                answers,
                prompts: Vec::new(),
            }
        }
    }

    impl Prompter for FakePrompter {
        fn input(&mut self, prompt: &str) -> Result<String, ChangelogError> {
            self.prompts.push(RecordedPrompt {
                prompt: prompt.to_string(),
                items: Vec::new(),
                default: 0,
            });
            match self.answers.remove(0) {
                Scripted::Input(value) => Ok(value),
                Scripted::Select(_) => panic!("scripted a select answer for an input prompt"),
            }
        }

        fn select(
            &mut self,
            prompt: &str,
            items: &[String],
            default: usize,
        ) -> Result<usize, ChangelogError> {
            self.prompts.push(RecordedPrompt {
                prompt: prompt.to_string(),
                items: items.to_vec(),
                default,
            });
            match self.answers.remove(0) {
                Scripted::Select(index) => Ok(index),
                Scripted::Input(_) => panic!("scripted an input answer for a select prompt"),
            }
        }

        fn input_optional(&mut self, prompt: &str) -> Result<String, ChangelogError> {
            self.input(prompt)
        }
    }

    struct DirGuard {
        dir: tempfile::TempDir,
        prev: PathBuf,
    }

    impl DirGuard {
        fn new() -> Self {
            let dir = tempfile::TempDir::new().unwrap();
            let prev = std::env::current_dir().unwrap();
            std::env::set_current_dir(dir.path()).unwrap();
            Self { dir, prev }
        }

        fn path(&self) -> &Path {
            self.dir.path()
        }
    }

    impl Drop for DirGuard {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.prev);
        }
    }

    fn written_entry(dir: &Path) -> Entry {
        let changelogs = dir.join(".changelogs");
        let files: Vec<_> = std::fs::read_dir(&changelogs)
            .expect("read .changelogs")
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("yml"))
            .collect();
        assert_eq!(files.len(), 1, "expected one entry, found {files:?}");
        let content = std::fs::read_to_string(&files[0]).unwrap();
        serde_yaml::from_str(&content).unwrap()
    }

    /// #97: at a terminal, `--title` and `--type` default `--bump` from the type and do not prompt.
    #[test]
    #[serial]
    fn terminal_title_and_type_default_bump_without_prompting() {
        let dir = DirGuard::new();
        let mut prompter = FakePrompter::new(vec![]);
        let result = run_in(
            GenArgs {
                title: Some("x".into()),
                entry_type: Some(EntryType::Feat),
                bump: None,
                author: Some("Test".into()),
                issue: None,
            },
            Session::Interactive(&mut prompter),
        );

        assert!(result.is_ok(), "{result:?}");
        assert!(
            prompter.prompts.is_empty(),
            "passing --title and --type must not prompt, prompted {:?}",
            prompter
                .prompts
                .iter()
                .map(|prompt| prompt.prompt.clone())
                .collect::<Vec<_>>()
        );
        let entry = written_entry(dir.path());
        assert_eq!(entry.bump, BumpLevel::Minor);
        assert_eq!(entry.title, "x");
        assert_eq!(entry.entry_type, EntryType::Feat);
    }

    /// #97: at a terminal, a custom type with no configured bump still asks for the bump.
    #[test]
    #[serial]
    fn terminal_custom_type_without_a_default_prompts_for_bump() {
        let dir = DirGuard::new();
        let mut prompter = FakePrompter::new(vec![Scripted::Select(2)]);
        let result = run_in(
            GenArgs {
                title: Some("x".into()),
                entry_type: Some(EntryType::Custom("perf".into())),
                bump: None,
                author: Some("Test".into()),
                issue: None,
            },
            Session::Interactive(&mut prompter),
        );

        assert!(result.is_ok(), "{result:?}");
        let prompts: Vec<_> = prompter
            .prompts
            .iter()
            .map(|prompt| prompt.prompt.as_str())
            .collect();
        assert_eq!(prompts, vec!["Bump level"]);
        assert_eq!(written_entry(dir.path()).bump, BumpLevel::Major);
    }

    /// Interactive gen prompts Title, then Type, then Bump, pre-selected at the chosen type's default.
    #[test]
    #[serial]
    fn terminal_prompts_title_type_then_bump_preselected_at_the_type_default() {
        let dir = DirGuard::new();
        let mut prompter = FakePrompter::new(vec![
            Scripted::Input("Ship the parser".into()),
            Scripted::Select(1),
            Scripted::Select(0),
        ]);
        let result = run_in(
            GenArgs {
                title: None,
                entry_type: None,
                bump: None,
                author: Some("Test".into()),
                issue: None,
            },
            Session::Interactive(&mut prompter),
        );

        assert!(result.is_ok(), "{result:?}");
        let prompts: Vec<_> = prompter
            .prompts
            .iter()
            .map(|prompt| prompt.prompt.as_str())
            .collect();
        assert_eq!(prompts, vec!["Title", "Type", "Bump level"]);
        assert_eq!(
            prompter.prompts[2].default, 0,
            "fix's default bump is patch, index 0"
        );
        assert_eq!(
            prompter.prompts[2].items,
            vec![
                "patch".to_string(),
                "minor".to_string(),
                "major".to_string()
            ]
        );

        let entry = written_entry(dir.path());
        assert_eq!(entry.title, "Ship the parser");
        assert_eq!(entry.entry_type, EntryType::Fix);
        assert_eq!(entry.bump, BumpLevel::Patch);
        assert_eq!(entry.author, Some("Test".into()));
    }

    /// #98: a blank `default_author` is unset, so detection supplies the name.
    #[test]
    fn blank_default_author_falls_through_to_detected_name() {
        let mut missing = Vec::new();
        let author = resolve_author(
            None,
            Some("   "),
            || Some("Local Only".into()),
            false,
            &mut Session::NoTerminal("stdin"),
            &mut missing,
        )
        .unwrap();
        assert_eq!(author, Some("Local Only".into()));
    }

    /// #98: with `require_author` off, one skippable prompt accepts an empty answer.
    #[test]
    fn optional_author_prompt_accepts_an_empty_answer() {
        let mut prompter = FakePrompter::new(vec![Scripted::Input(String::new())]);
        let mut session = Session::Interactive(&mut prompter);
        let mut missing = Vec::new();
        let author =
            resolve_author(None, None, || None, false, &mut session, &mut missing).unwrap();
        assert_eq!(author, None);
        let prompts: Vec<_> = prompter
            .prompts
            .iter()
            .map(|prompt| prompt.prompt.as_str())
            .collect();
        assert_eq!(prompts, vec!["Author (Enter to skip)"]);
    }

    /// #98: with `require_author` on, a blank answer is asked again and the stored name is trimmed.
    #[test]
    fn required_author_prompt_retries_until_the_answer_is_non_blank() {
        let mut prompter = FakePrompter::new(vec![
            Scripted::Input("   ".into()),
            Scripted::Input("  Ada  ".into()),
        ]);
        let mut session = Session::Interactive(&mut prompter);
        let mut missing = Vec::new();
        let author = resolve_author(None, None, || None, true, &mut session, &mut missing).unwrap();
        assert_eq!(author, Some("Ada".into()));
        let prompts: Vec<_> = prompter
            .prompts
            .iter()
            .map(|prompt| prompt.prompt.as_str())
            .collect();
        assert_eq!(prompts, vec!["Author", "Author"]);
    }
}
