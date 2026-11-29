// Copying selected text puts plain text on the clipboard, and the desktop
// right-click menu shows only over a selection or a text field
// (crates/shell/src/plain-copy.js). Runs the production script against a small
// fake document, so it needs no browser.
const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');

const SCRIPT = readFileSync(join(__dirname, '../src/plain-copy.js'), 'utf8');

function boot(menu) {
  const listeners = {};
  const selection = { text: '', get isCollapsed() { return !this.text; }, toString() { return this.text; } };
  const window = { getSelection: () => selection };
  const document = { addEventListener: (type, fn) => { (listeners[type] ||= []).push(fn); } };
  const run = () => new Function('window', 'document', `{ const MENU = ${menu};\n${SCRIPT}\n}`)(window, document);
  run();
  const fire = (type, target = el()) => {
    const data = {};
    const event = {
      type, target, defaultPrevented: false,
      clipboardData: { setData: (kind, value) => { data[kind] = value; } },
      preventDefault() { this.defaultPrevented = true; },
    };
    for (const fn of listeners[type] || []) fn(event);
    return { event, data };
  };
  return { window, selection, listeners, fire, run };
}

const el = (field = false) => ({ closest: sel => (field && sel.includes('input') ? {} : null), isContentEditable: false });

test('copy writes only plain text from the selection', () => {
  const app = boot(true);
  app.selection.text = '  Hyponatraemia <135 mmol/L   \n\n\n\nSIADH  ';
  const { event, data } = app.fire('copy');
  assert.equal(event.defaultPrevented, true);
  assert.deepEqual(Object.keys(data), ['text/plain']);
  assert.equal(data['text/plain'], 'Hyponatraemia <135 mmol/L\n\nSIADH');
});

test('Arabic and mixed text is copied as it reads', () => {
  const app = boot(false);
  app.selection.text = 'نقص الصوديوم SIADH';
  assert.equal(app.fire('copy').data['text/plain'], 'نقص الصوديوم SIADH');
});

test('text fields keep their own copy', () => {
  const app = boot(true);
  app.selection.text = 'typed answer';
  const { event, data } = app.fire('copy', el(true));
  assert.equal(event.defaultPrevented, false);
  assert.deepEqual(data, {});
});

test('nothing selected leaves the system copy alone', () => {
  const app = boot(true);
  const { event, data } = app.fire('copy');
  assert.equal(event.defaultPrevented, false);
  assert.deepEqual(data, {});
});

test('desktop right-click shows the system menu over a selection or a field only', () => {
  const app = boot(true);
  assert.equal(app.fire('contextmenu').event.defaultPrevented, true, 'empty spot: no Reload menu');
  assert.equal(app.fire('contextmenu', el(true)).event.defaultPrevented, false, 'text field');
  app.selection.text = 'Conn syndrome';
  assert.equal(app.fire('contextmenu').event.defaultPrevented, false, 'selection: Copy is there');
});

test('Android and the web never block the menu or long-press', () => {
  const app = boot(false);
  assert.equal(app.fire('contextmenu').event.defaultPrevented, false);
});

test('running the script again only updates its setting', () => {
  const app = boot(false);
  new Function('window', 'document', `{ const MENU = true;\n${SCRIPT}\n}`)(app.window, { addEventListener() { throw new Error('added twice'); } });
  assert.equal(app.listeners.copy.length, 1);
  assert.equal(app.fire('contextmenu').event.defaultPrevented, true);
});
