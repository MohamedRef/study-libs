// The study timer's activity clock (study_ui::StudyTimer). It counts only
// time the learner is plausibly studying: the page is visible, the window
// has focus, and he touched, scrolled, typed or moved the pointer within the
// last IDLE ms. Going idle takes back what was counted since the last input
// beyond GRACE, so leaving the phone on the table costs at most a minute.
// Every FLUSH ms (and when the page hides or loses focus) it sends the
// milliseconds counted since the last send; a correction is negative. It
// stops by itself once its timer element (data-study-timer="__ID__") is gone.
(() => {
  const ID = "__ID__";
  const TICK = 5000, FLUSH = 20000, IDLE = 180000, GRACE = 60000;
  let last = performance.now(), lastFlush = last, lastInput = last;
  let pending = 0, sinceInput = 0, focused = true, idle = false, stopped = false;
  const visible = () => document.visibilityState !== "hidden";
  const step = () => {
    const now = performance.now();
    // A frozen page (a phone asleep) must not count the gap when it wakes.
    const d = Math.min(Math.max(now - last, 0), TICK * 2);
    last = now;
    if (visible() && focused && !idle) { pending += d; sinceInput += d; }
  };
  const send = () => {
    if (pending !== 0) {
      try { dioxus.send(Math.round(pending)); } catch (_) {}
      pending = 0;
    }
    lastFlush = performance.now();
  };
  const input = () => {
    step();
    lastInput = performance.now();
    sinceInput = 0;
    focused = true;
    idle = false;
  };
  const leave = () => { step(); send(); };
  const blur = () => { step(); focused = false; send(); };
  const focus = () => { step(); focused = true; };
  const inputs = ["pointerdown", "pointermove", "keydown", "wheel", "touchstart", "scroll"];
  const opts = { capture: true, passive: true };
  inputs.forEach((e) => document.addEventListener(e, input, opts));
  document.addEventListener("visibilitychange", leave);
  window.addEventListener("pagehide", leave);
  window.addEventListener("blur", blur);
  window.addEventListener("focus", focus);
  const stop = () => {
    if (stopped) return;
    stopped = true;
    clearInterval(timer);
    inputs.forEach((e) => document.removeEventListener(e, input, opts));
    document.removeEventListener("visibilitychange", leave);
    window.removeEventListener("pagehide", leave);
    window.removeEventListener("blur", blur);
    window.removeEventListener("focus", focus);
  };
  const timer = setInterval(() => {
    step();
    if (!document.querySelector(`[data-study-timer="${ID}"]`)) { send(); stop(); return; }
    if (!idle && performance.now() - lastInput >= IDLE) {
      idle = true;
      pending -= Math.max(0, sinceInput - GRACE);
      sinceInput = 0;
      send();
    }
    if (performance.now() - lastFlush >= FLUSH) send();
  }, TICK);
})();
