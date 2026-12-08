// Expressive Code themes rendered from the design tokens.
//
// Expressive Code takes literal colours from VS Code theme JSON, not CSS
// variables, so the light and dark themes are built from the values in
// src/styles/tokens.css at config time. Change a colour there and the code
// blocks follow on the next build. Nothing is written to disk.
import { readFileSync } from 'node:fs';

const tokensCss = readFileSync(new URL('../styles/tokens.css', import.meta.url), 'utf8');

/** Read the custom properties declared in the first block whose selector matches. */
function block(selectorPattern) {
  const match = tokensCss.match(new RegExp(`${selectorPattern}\\s*\\{([^}]*)\\}`));
  if (!match) throw new Error(`tokens.css: no block for ${selectorPattern}`);
  const vars = {};
  for (const [, name, value] of match[1].matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)) vars[name] = value.trim();
  return vars;
}

const palettes = {
  light: block(':root,\\s*:root\\[data-theme="light"\\]'),
  dark: block(':root\\[data-theme="dark"\\]'),
};

/** @param {'light' | 'dark'} type */
function theme(type) {
  const t = palettes[type];
  const v = (name) => {
    const value = t[name];
    if (!value) throw new Error(`tokens.css: ${name} missing in the ${type} theme`);
    return value;
  };
  const scope = (scopes, foreground, fontStyle) => ({
    scope: scopes,
    settings: { foreground, ...(fontStyle ? { fontStyle } : {}) },
  });
  return {
    name: `logcraft-${type}`,
    type,
    colors: {
      'editor.background': v('--color-code-bg'),
      'editor.foreground': v('--color-text'),
      'editor.selectionBackground': v('--color-selection-bg'),
      'editorGroupHeader.tabsBackground': v('--color-bg-subtle'),
      'editorGroupHeader.tabsBorder': v('--color-border'),
      'tab.activeBackground': v('--color-bg-subtle'),
      'tab.activeForeground': v('--color-text'),
      'tab.activeBorderTop': '#00000000',
      'tab.border': v('--color-border'),
      'titleBar.activeBackground': v('--term-bar'),
      'titleBar.activeForeground': v('--term-muted'),
      'titleBar.border': v('--term-border'),
      'terminal.background': v('--term-bg'),
      'terminal.foreground': v('--term-text'),
      'terminal.ansiGreen': v('--color-success'),
      focusBorder: v('--color-focus'),
    },
    tokenColors: [
      scope(['comment', 'punctuation.definition.comment'], v('--syntax-comment'), 'italic'),
      scope(['string', 'string.quoted', 'string.unquoted', 'markup.inline.raw'], v('--syntax-string')),
      scope(['constant.numeric', 'constant.language', 'constant.character'], v('--syntax-number')),
      scope(
        [
          'entity.name.tag',
          'support.type.property-name',
          'meta.object-literal.key',
          'variable.other.readwrite',
          'variable.other.normal',
          'variable.other.key',
          'keyword.other.definition.ini',
        ],
        v('--syntax-key'),
      ),
      scope(['punctuation', 'meta.brace', 'keyword.operator'], v('--syntax-punct')),
      scope(['markup.heading', 'entity.name.section'], v('--color-text'), 'bold'),
      scope(['markup.bold'], v('--color-text'), 'bold'),
      scope(['markup.italic'], v('--color-text'), 'italic'),
      // Shell commands read as plain text, not as a row of green "strings".
      scope(
        ['string.unquoted.argument.shell', 'entity.name.command.shell', 'support.function.builtin.shell', 'entity.name.function.call.shell'],
        v('--color-text'),
      ),
      scope(['constant.other.option'], v('--color-text')),
      // Terminal sessions (`console`): the prompt is the marker, output is muted.
      scope(['punctuation.separator.prompt.shell-session', 'entity.other.prompt-prefix.shell-session'], v('--term-prompt')),
      scope(['meta.output.shell-session'], v('--term-muted')),
    ],
  };
}

/** Dark first: Starlight's base theme, and the token colours terminals always use. */
export const ecThemes = [theme('dark'), theme('light')];
