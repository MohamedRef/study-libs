// The study timer's activity clock (crates/ui/assets/study-timer.js) counts
// only visible, focused, recently active time and takes back idle time.
// Runs the production script against a fake page and clock, so it needs no
// browser.
const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');

const SCRIPT = readFileSync(join(__dirname, '../assets/study-timer.js'), 'utf8').replace(/__ID__/g, '7');

function boot() {
  let now = 0;
  let tick = null;
  const sent = [];
  const docListeners = {};
  const winListeners = {};
  let alive = true;
  const document = {
    visibilityState: 'visible',
    addEventListener: (t, fn) => { (docListeners[t] ||= new Set()).add(fn); },
    removeEventListener: (t, fn) => { docListeners[t]?.delete(fn); },
    querySelector: sel => (alive && sel === '[data-study-timer="7"]' ? {} : null),
  };
  const window = {
    addEventListener: (t, fn) => { (winListeners[t] ||= new Set()).add(fn); },
    removeEventListener: (t, fn) => { winListeners[t]?.delete(fn); },
  };
  const performance = { now: () => now };
  const dioxus = { send: v => sent.push(v) };
  const setInterval = fn => { tick = fn; return 1; };
  const clearInterval = () => { tick = null; };
  new Function('document', 'window', 'performance', 'dioxus', 'setInterval', 'clearInterval', SCRIPT)(
    document, window, performance, dioxus, setInterval, clearInterval);
  const wait = ms => { for (let t = 0; t < ms; t += 5000) { now += 5000; tick?.(); } };
  const doc = t => docListeners[t]?.forEach(fn => fn({}));
  const win = t => winListeners[t]?.forEach(fn => fn({}));
  const total = () => sent.reduce((a, b) => a + b, 0);
  return { wait, doc, win, sent, total, document, kill: () => { alive = false; }, running: () => tick !== null,
    listeners: () => Object.values(docListeners).reduce((n, s) => n + s.size, 0) };
}

test('active reading counts, in reports at most every 20 seconds', () => {
  const app = boot();
  for (let i = 0; i < 6; i++) { app.wait(20000); app.doc('scroll'); }
  assert.equal(app.total(), 120000);
  assert.ok(app.sent.every(v => v <= 25000), app.sent.join());
});

test('a hidden page (app in the background) does not count', () => {
  const app = boot();
  app.wait(10000);
  app.document.visibilityState = 'hidden';
  app.doc('visibilitychange');
  app.wait(600000);
  app.document.visibilityState = 'visible';
  app.doc('visibilitychange');
  app.doc('pointerdown');
  app.wait(20000);
  assert.equal(app.total(), 30000);
});

test('another window in front does not count until he comes back', () => {
  const app = boot();
  app.win('blur');
  app.wait(120000);
  assert.equal(app.total(), 0);
  app.win('focus');
  app.wait(20000);
  assert.equal(app.total(), 20000);
});

test('going idle keeps one minute after the last input and stops counting', () => {
  const app = boot();
  app.doc('keydown');
  app.wait(600000); // ten minutes away from the phone, screen still on
  assert.equal(app.total(), 60000);
  app.doc('touchstart');
  app.wait(20000);
  assert.equal(app.total(), 80000);
});

test('the clock stops and lets go of the page once the timer is gone', () => {
  const app = boot();
  app.wait(10000);
  app.kill();
  app.wait(5000);
  assert.equal(app.running(), false);
  assert.equal(app.listeners(), 0);
  assert.equal(app.total(), 15000);
});
