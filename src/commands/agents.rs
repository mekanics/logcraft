//! `logcraft agents`: this project's changelog instructions for AGENTS.md, as Markdown on stdout.

use crate::config::Config;
use crate::error::ChangelogError;

pub struct AgentsArgs {
    pub command: String,
    pub base: String,
}

pub fn render(_config: &Config, _args: &AgentsArgs) -> Result<String, ChangelogError> {
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TypeDef;

    fn args() -> AgentsArgs {
        AgentsArgs {
            command: "logcraft".into(),
            base: "origin/main".into(),
        }
    }

    /// Cells of a Markdown table row, split on unescaped `|`.
    fn cells(row: &str) -> Vec<String> {
        let inner = row
            .strip_prefix('|')
            .and_then(|row| row.strip_suffix('|'))
            .unwrap_or_else(|| panic!("not a table row: {row}"));
        let mut cells = vec![String::new()];
        let mut escaped = false;
        for c in inner.chars() {
            if c == '|' && !escaped {
                cells.push(String::new());
            } else {
                cells.last_mut().unwrap().push(c);
            }
            escaped = c == '\\';
        }
        cells
            .into_iter()
            .map(|cell| cell.trim().to_string())
            .collect()
    }

    /// T-B8: a `|` in a heading is escaped, so the row keeps exactly three cells.
    #[test]
    fn pipe_in_a_heading_is_an_escaped_cell() {
        let mut config = Config::default();
        config.type_definitions.insert(
            "split".into(),
            TypeDef {
                heading: Some("A | B".into()),
                bump: None,
                order: None,
            },
        );

        let markdown = render(&config, &args()).unwrap();

        let row = markdown
            .lines()
            .find(|line| line.starts_with("| `split` |"))
            .unwrap_or_else(|| panic!("no row for `split` in:\n{markdown}"));
        assert_eq!(cells(row), ["`split`", "none, pass --bump", "A \\| B"]);
    }
}
