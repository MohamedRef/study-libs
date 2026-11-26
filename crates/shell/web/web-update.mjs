// An open lesson keeps running until the learner chooses to reload it.
export function watchWebUpdates(workers, announce, page = document, timers = window) {
  if (!workers) return;
  let previous = workers.controller;
  workers.addEventListener("controllerchange", () => {
    const current = workers.controller;
    if (previous && current && current !== previous) announce();
    previous = current;
  });

  workers.register("./sw.js", { updateViaCache: "none" }).then((registration) => {
    const interval = 5 * 60 * 1000;
    let lastCheck = 0;
    function check() {
      if (page.hidden || Date.now() - lastCheck < interval) return;
      lastCheck = Date.now();
      registration.update().catch(() => {});
    }
    check();
    page.addEventListener("visibilitychange", check);
    timers.setInterval(check, interval);
  }).catch(() => {});
}

export function showWebUpdate(message) {
  if (document.getElementById("web-update")) return;
  const note = document.createElement("div");
  note.id = "web-update";
  note.setAttribute("role", "status");
  const text = document.createElement("span");
  text.textContent = message;
  const later = document.createElement("button");
  later.textContent = "بعدين";
  later.onclick = () => note.remove();
  const open = document.createElement("button");
  open.className = "go";
  open.textContent = "افتحها";
  open.onclick = () => {
    open.disabled = later.disabled = true;
    open.textContent = "لحظة…";
    // Give the current autosave cycle time to finish before navigation.
    setTimeout(() => location.reload(), 1600);
  };
  note.append(text, later, open);
  document.body.append(note);
}
