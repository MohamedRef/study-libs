// Tells the app whether it is in front: `true` when it comes back (shown,
// focused, restored from the page cache, or back online while shown) and
// `false` as it goes to the back or the page is left. The app pulls on
// `true` and pushes its outbox at once on `false`, before Android or the
// browser takes the network away.
const send = () => dioxus.send(!document.hidden);
document.addEventListener("visibilitychange", send);
window.addEventListener("focus", send);
window.addEventListener("pageshow", send);
window.addEventListener("online", send);
window.addEventListener("pagehide", () => dioxus.send(false));
await new Promise(() => {});
