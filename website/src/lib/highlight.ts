// Tiny, deterministic highlighters for the marketing artifacts (DESIGN.md
// "Terminal block" and "Code block"). The docs use Expressive Code; the
// marketing pages show a few fixed transcripts and files, so a line-based
// classifier is enough and keeps the markup the design specifies.

const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** JSON-ish output inside a terminal: keys blue, strings green, numbers and literals orange. */
function jsonLine(line: string): string {
  return esc(line)
    .replace(/(&quot;|")((?:[^"\\]|\\.)*)"(\s*:)/g, '<span class="key">"$2"</span>$3')
    .replace(/(:\s*|\[\s*|^\s+)"((?:[^"\\]|\\.)*)"/g, (_m, pre, str) => `${pre}<span class="str">"${str}"</span>`)
    .replace(/(:\s*)(-?\d+(?:\.\d+)?|true|false|null)(?=\s*,?\s*$)/g, '$1<span class="num">$2</span>');
}

/** Classify one line of terminal output. */
function outputLine(line: string, inJson: boolean): string {
  if (inJson) return jsonLine(line);
  // logcraft's failures, and git's merge conflict with its markers.
  if (/^(Error:|FAILED|These changes need|CONFLICT|Automatic merge failed|<{7}|={7}|>{7})/.test(line)) return `<span class="err">${esc(line)}</span>`;
  if (/^(OK:|Entry requirement satisfied\.|Merge made by)/.test(line)) return `<span class="ok">${esc(line)}</span>`;
  // A bare number is an exit status (`echo $?`).
  if (/^\d+$/.test(line)) return `<span class="num">${esc(line)}</span>`;
  if (/^# /.test(line)) return `<span class="f">${esc(line)}</span>`;
  if (/^#{2,3} /.test(line)) return `<span class="h">${esc(line)}</span>`;
  if (/^- /.test(line) || line === '') return esc(line);
  return `<span class="o">${esc(line)}</span>`;
}

/** A `console` session: `$ ` lines are commands, everything else is output. */
export function session(text: string): { html: string; commands: string[] } {
  const commands: string[] = [];
  let inJson = false;
  const lines = text.replace(/\n$/, '').split('\n').map((line) => {
    if (line.startsWith('$ ')) {
      inJson = false;
      commands.push(line.slice(2));
      return `<span class="p" aria-hidden="true">$ </span><span class="cmd">${esc(line.slice(2))}</span>`;
    }
    if (line === '{') inJson = true;
    const out = outputLine(line, inJson && line !== '{' && line !== '}');
    if (line === '}') inJson = false;
    return out;
  });
  return { html: lines.join('\n'), commands };
}

/** A YAML or shell file, one `.l` span per line for CSS line numbers. */
export function file(text: string, lang: string): string {
  const lines = text.replace(/\n$/, '').split('\n');
  return lines
    .map((line) => {
      let html: string;
      if (/^\s*#/.test(line)) html = `<span class="c">${esc(line)}</span>`;
      else if (lang === 'yaml') {
        const m = line.match(/^(\s*-?\s*)([\w.-]+)(:)(.*)$/);
        if (m) {
          const [, indent, key, colon, rest] = m;
          html = `${esc(indent)}<span class="k">${esc(key)}</span><span class="pu">${colon}</span>${yamlValue(rest)}`;
        } else html = yamlValue(line);
      } else html = esc(line);
      return `<span class="l">${html}</span>`;
    })
    .join('');
}

function yamlValue(rest: string): string {
  const m = rest.match(/^(\s*)(.*?)(\s+#.*)?$/);
  if (!m) return esc(rest);
  const [, space, value, comment = ''] = m;
  let v = esc(value);
  if (/^\[.*\]$/.test(value)) {
    v = esc(value).replace(/('[^']*'|"[^"]*"|[^\s,[\]]+)/g, '<span class="s">$1</span>').replace(/([[\],])/g, '<span class="pu">$1</span>');
  } else if (value) v = `<span class="s">${v}</span>`;
  return `${space}${v}${comment ? `<span class="c">${esc(comment)}</span>` : ''}`;
}
