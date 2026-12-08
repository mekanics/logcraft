// Expressive Code config, shared by Markdown code blocks and the <Code> component.
import { defineEcConfig } from '@astrojs/starlight/expressive-code';
import { ecThemes } from './src/lib/ec-themes.mjs';

const SESSION_LANGUAGES = new Set(['console', 'shellsession']);

/** Find the first hast element matching `test`, depth first. */
function find(node, test) {
  if (test(node)) return node;
  for (const child of node.children ?? []) {
    const hit = find(child, test);
    if (hit) return hit;
  }
  return undefined;
}

/**
 * Content book 8.4 and 1.5: the copy button on a `console` block copies only
 * the commands (lines that start with `$ `), without the prompt, and says so.
 */
const pluginCopyCommands = {
  name: 'logcraft: copy commands from sessions',
  hooks: {
    postprocessRenderedBlock: ({ codeBlock, renderData }) => {
      if (!SESSION_LANGUAGES.has(codeBlock.language)) return;
      // Sessions never wrap (DESIGN.md), so their <pre> can scroll: make it
      // focusable, as axe's scrollable-region-focusable rule requires.
      const pre = find(renderData.blockAst, (n) => n.type === 'element' && n.tagName === 'pre');
      if (pre) pre.properties['tabindex'] = '0';
      const button = find(renderData.blockAst, (n) => n.type === 'element' && n.tagName === 'button');
      if (!button) return;
      const commands = codeBlock.code
        .split('\n')
        .filter((line) => line.startsWith('$ '))
        .map((line) => line.slice(2));
      button.properties['dataCode'] = commands.join('\u007f');
      button.properties['title'] = 'Copy commands without output';
      button.properties['dataCopyLabel'] = 'Copy commands';
    },
  },
};

export default defineEcConfig({
  themes: ecThemes,
  useStarlightUiThemeColors: false,
  plugins: [pluginCopyCommands],
  // Long --help lines wrap instead of making the <pre> a scroll region that
  // fails axe's scrollable-region-focusable rule (tech-stack, spike finding).
  defaultProps: { wrap: true, overridesByLang: { console: { wrap: false }, shellsession: { wrap: false } } },
  frames: { showCopyToClipboardButton: true, removeCommentsWhenCopyingTerminalFrames: true },
  styleOverrides: {
    borderRadius: 'var(--radius-md)',
    borderColor: 'var(--color-border)',
    codeFontFamily: 'var(--font-mono)',
    codeFontSize: 'var(--text-code)',
    codeLineHeight: 'var(--leading-code)',
    uiFontFamily: 'var(--font-mono)',
    uiFontSize: 'var(--text-xs)',
    frames: {
      shadowColor: 'transparent',
      frameBoxShadowCssValue: 'none',
      terminalTitlebarDotsOpacity: '0',
      editorActiveTabIndicatorTopColor: 'transparent',
      editorActiveTabIndicatorBottomColor: 'transparent',
    },
  },
});
