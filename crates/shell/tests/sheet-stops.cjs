const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const vm = require("node:vm");

const script = readFileSync(join(__dirname, "../src/sheet-stops.js"), "utf8");
const choose = vm.runInNewContext(script + "\n sheetStop");
assert.equal(choose(0.34, 0), 0.32);
assert.equal(choose(0.66, 0), 0.66);
assert.equal(choose(0.11, 0), null);
assert.equal(choose(0.5, 0.6), 0.32);
assert.equal(choose(0.32, 0.6), null);
assert.equal(choose(0.5, -0.6), 0.56);
assert.equal(choose(0.9, -0.6), 0.94);
