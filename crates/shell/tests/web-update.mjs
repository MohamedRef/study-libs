import test from "node:test";
import assert from "node:assert/strict";
import { watchWebUpdates } from "../web/web-update.mjs";

test("first installation is silent, the next controller offers a reload", async () => {
  const workers = new EventTarget();
  const page = new EventTarget();
  let checks = 0;
  let offers = 0;
  workers.register = async (path, options) => {
    assert.equal(path, "./sw.js");
    assert.equal(options.updateViaCache, "none");
    return { update: async () => { checks++; } };
  };
  watchWebUpdates(workers, () => offers++, page, { setInterval() {} });
  await Promise.resolve();
  assert.equal(checks, 1);
  page.dispatchEvent(new Event("visibilitychange"));
  assert.equal(checks, 1);
  workers.controller = {};
  workers.dispatchEvent(new Event("controllerchange"));
  assert.equal(offers, 0);
  workers.controller = {};
  workers.dispatchEvent(new Event("controllerchange"));
  workers.dispatchEvent(new Event("controllerchange"));
  assert.equal(offers, 1);
});
