// Runs inside the computer-use REPL. Makes `app.click(42)` glide.
//
// The service animates its cursor only for clicks at coordinates. Asking the agent for those costs a
// screenshot and its aim. Here the agent names the element; the proxy sends, with each script that
// clicks, where the window's elements are at that moment, and this turns the index into a point.
// That holds only until the script does something, so its first action may glide and the rest go
// through by index, as does any click whose element is not found for certain.

// `16 button Description: 4, ID: Four, Secondary Actions: …` or `11 button Divide`
const LINE = /^([~+]?)\s*(\d+) (.+)$/;
const ROLES = /^(menu button|pop up button|radio button|toggle button|disclosure triangle|button|checkbox|link|tab|switch|text field|search text field|text entry area|cell|row|image|heading|text)\b/;
function describe(rest) {
  const role = rest.match(ROLES)?.[1];
  if (!role) return;
  const text = rest.slice(role.length).replace(/^\s*\([^)]*\)/, '').trim();
  const field = name => text.match(new RegExp(`(?:^|, )${name}: (.*?)(?=, (?:Description|Help|ID|Value|URL|Placeholder|Secondary Actions): |$)`))?.[1];
  const plain = /^(Description|Help|ID|Value|URL|Placeholder|Secondary Actions): /.test(text) ? '' : text.replace(/, (?:Description|Help|ID|Value|URL|Placeholder|Secondary Actions): .*$/, '');
  return { role, label: field('Description') ?? plain, identifier: field('ID') ?? '' };
}

// Elements by index, kept up to date from full trees and from diffs.
function learn(tree, text) {
  const diff = text.startsWith('The following is a diff');
  if (text.startsWith('There has been no change')) return;
  if (!diff) tree.clear();
  for (const m of text.matchAll(/^Removed element IDs: (.+)$/gm)) {
    for (const range of m[1].split(',')) {
      const [from, to = from] = range.trim().split('-').map(Number);
      for (let i = from; i <= to; i++) tree.delete(i);
    }
  }
  for (const line of text.split('\n')) {
    const m = line.match(LINE);
    if (m) tree.set(Number(m[2]), m[3]);
  }
}

function imageSize(bytes) {
  const b = Buffer.from(bytes);
  if (b[0] === 0x89) return [b.readUInt32BE(16), b.readUInt32BE(20)];
  for (let i = 2; i < b.length - 9; ) {
    if (b[i] !== 0xff) i++;
    else if (b[i + 1] >= 0xc0 && b[i + 1] <= 0xc3) return [b.readUInt16BE(i + 7), b.readUInt16BE(i + 5)];
    else i += 2 + b.readUInt16BE(i + 2);
  }
}

// How long positions hold in a script that has done nothing yet: it may be waiting for a page.
const FRESH_MS = 500;
let positions; // of this script, until its first action
let armedAt = 0;

export function arm(table) {
  positions = table;
  armedAt = Date.now();
}

function wrap(app, name) {
  const original = { ...app };
  const tree = new Map();
  let title;
  let scale; // screenshot pixels per point, for a window of size w x h
  const read = text => {
    if (typeof text !== 'string') return;
    title = text.match(/Window: "(.*?)"(?:, App| with|\.)/)?.[1] ?? title;
    learn(tree, text);
  };
  app.getAXState = async options => {
    const text = await original.getAXState(options);
    read(text);
    return text;
  };
  app.getAXStateAndScreenshot = async options => {
    const both = await original.getAXStateAndScreenshot(options);
    read(both?.state);
    return both;
  };
  for (const act of ['paste', 'drag', 'pressKey', 'scroll', 'selectText', 'setValue', 'typeText', 'performSecondaryAction']) {
    app[act] = (...args) => {
      positions = undefined;
      return original[act](...args);
    };
  }

  async function locate(index, table) {
    if (!table) return 'not the first action';
    if (table.no) return table.no;
    if (Date.now() - armedAt > FRESH_MS) return 'too long ago';
    if (table.app !== name || (title && table.window && !title.startsWith(table.window) && !table.window.startsWith(title))) return 'another window';
    const what = tree.has(index) && describe(tree.get(index));
    if (!what || (!what.label && !what.identifier)) return 'nothing to know it by';
    const key = JSON.stringify(what);
    const same = [...tree.values()].filter(rest => JSON.stringify(describe(rest) ?? 0) === key).length;
    const rows = table.rows.filter(([role, labels, identifier]) =>
      role === what.role && (!what.identifier || identifier === what.identifier) &&
      (!what.label || labels.includes(what.label) || (!what.identifier && identifier === what.label)));
    // Of two alike there is no telling which is which.
    if (rows.length !== 1 || same !== 1) return `${same} alike, ${rows.length} on screen`;
    const [, , , x, y] = rows[0];
    if (x === undefined) return 'out of reach';
    if (scale?.w !== table.w || scale?.h !== table.h) {
      const size = imageSize(await original.getScreenshot({ emit: false }));
      if (!size || Math.abs(size[0] / table.w - size[1] / table.h) > 0.05) return 'scale unclear';
      scale = { w: table.w, h: table.h, by: size[0] / table.w };
    }
    return [Math.round(x * scale.by), Math.round(y * scale.by)];
  }

  app.click = async (target, options) => {
    const table = positions;
    positions = undefined;
    if (typeof target !== 'number') return original.click(target, options);
    const at = await locate(target, table).catch(error => String(error));
    globalThis.__glideLog?.push([target, at]);
    return original.click(Array.isArray(at) ? at : target, options);
  };
}

export function install(cua) {
  const { getApp } = cua;
  cua.getApp = async (name, ...rest) => {
    const app = await getApp.call(cua, name, ...rest);
    if (typeof name === 'string' && typeof app?.click === 'function') {
      try {
        wrap(app, name);
        await app.getAXState({ emit: false, disableDiffing: true });
      } catch {
        // Without the tree every click goes through by index.
      }
    }
    return app;
  };
}
