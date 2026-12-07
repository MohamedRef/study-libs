// The study timer's activity clock (study_ui::StudyTimer). It counts only
// time the learner is plausibly studying: the page is visible, the window
// has focus, and he touched, scrolled, typed or moved the pointer within the
// last IDLE ms. Going idle takes back what was counted since the last input
// beyond GRACE, so leaving the phone on the table costs at most a minute.
// Every FLUSH ms (and when the page hides or loses focus) it sends the
// milliseconds counted since the last send; a correction is negative. It
// stops by itself once its timer element (data-study-timer="__ID__") is gone.
// While the timer's card is open it also keeps the card's stopwatch live,
// once a second: the app's today (data-base-ms) plus what is counted here
// but not yet reflected there.
(() => {
  const ID = "__ID__";
  const TICK = 5000, FLUSH = 20000, IDLE = 180000, GRACE = 60000;
  let last = performance.now(), lastFlush = last, lastInput = last;
  let pending = 0, sinceInput = 0, focused = true, idle = false, stopped = false;
  // Sent since the app last changed today's base, so the stopwatch does not
  // dip in the moment between a report and the app's new number.
  let sent = 0, seenBase = null;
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
      sent += pending;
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
    clearInterval(watch);
    document.removeEventListener("toggle", paint, { capture: true });
    inputs.forEach((e) => document.removeEventListener(e, input, opts));
    document.removeEventListener("visibilitychange", leave);
    window.removeEventListener("pagehide", leave);
    window.removeEventListener("blur", blur);
    window.removeEventListener("focus", focus);
  };
  const two = (n) => String(n).padStart(2, "0");
  const clock = (ms) => {
    const s = Math.floor(Math.max(ms, 0) / 1000);
    const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, sec = s % 60;
    return h > 0 ? `${h}:${two(m)}:${two(sec)}` : m > 0 ? `${two(m)}:${two(sec)}` : two(sec);
  };
  const paint = () => {
    const root = document.querySelector(`[data-study-timer="${ID}"]`);
    const card = root && root.querySelector(".study-timer-card");
    const num = card && card.querySelector("[data-base-ms]");
    if (!num) return;
    let open = false;
    try { open = card.matches(":popover-open"); } catch (_) {}
    if (!open) return;
    step();
    const base = Number(num.getAttribute("data-base-ms")) || 0;
    if (base !== seenBase) { seenBase = base; sent = 0; }
    const text = clock(base + sent + pending);
    // Change the text node itself, so the app's own render keeps its node.
    const node = num.firstChild;
    if (node && node.nodeType === 3) { if (node.nodeValue !== text) node.nodeValue = text; }
    else num.textContent = text;
  };
  const watch = setInterval(paint, 1000);
  document.addEventListener("toggle", paint, { capture: true });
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
