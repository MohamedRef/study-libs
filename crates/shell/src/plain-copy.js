// Copying gives the words themselves. Cmd/Ctrl+C, the Mac Edit menu and the
// system Copy (right-click, long-press) put plain text on the clipboard, not
// the page's styled HTML: some apps paste that as a picture, others paste the
// app's colours and boxes along with the words. Text fields keep their own
// copy, which is already plain.
//
// MENU is set by `plain_copy_script`: true on the desktop WebView, where the
// system's right-click menu shows only over a selection or a text field (it
// brings Copy there; on an empty spot it would only offer Reload).
(() => {
  const NS = "__studyCopy";
  if (window[NS]) {
    window[NS].menu = MENU;
    return;
  }
  const state = { menu: MENU };
  window[NS] = state;

  const editable = (el) =>
    Boolean(el && (el.closest?.('input, textarea, [contenteditable=""], [contenteditable="true"]') || el.isContentEditable));

  // Plain text a person would paste: no-break spaces become spaces, trailing
  // spaces go, and blank-line runs shrink to one blank line.
  const plain = (text) =>
    text
      .replace(/\r\n?/g, "\n")
      .replace(/ /g, " ")
      .replace(/[ \t]+\n/g, "\n")
      .replace(/\n{3,}/g, "\n\n")
      .replace(/^\s+|\s+$/g, "");

  const selected = () => {
    const sel = window.getSelection?.();
    return sel && !sel.isCollapsed ? String(sel) : "";
  };

  const onCopy = (e) => {
    if (e.defaultPrevented || editable(e.target) || !e.clipboardData) return;
    const text = plain(selected());
    if (!text) return;
    e.clipboardData.setData("text/plain", text);
    e.preventDefault();
  };

  const onMenu = (e) => {
    if (!state.menu || e.defaultPrevented || editable(e.target)) return;
    if (selected().trim()) return;
    e.preventDefault();
  };

  document.addEventListener("copy", onCopy);
  document.addEventListener("contextmenu", onMenu);
  state.plain = plain;
})();
