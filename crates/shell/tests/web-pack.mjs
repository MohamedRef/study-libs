import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, writeFileSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fetchPack } from "../web/web-pack.mjs";

const here = new URL(".", import.meta.url).pathname;

test("a pack split into parts joins back byte for byte", async () => {
  const dir = mkdtempSync(join(tmpdir(), "pack-"));
  // 45 MiB: three parts (20 + 20 + 5), each under the 25 MiB asset limit.
  const pack = Buffer.alloc(45 * 1024 * 1024);
  for (let i = 0; i < pack.length; i += 4093) pack[i] = i % 251;
  writeFileSync(join(dir, "content.pack"), pack);
  const parts = Number(
    execFileSync("python3", [join(here, "../web/split-pack.py"), join(dir, "content.pack"), dir]).toString(),
  );
  assert.equal(parts, 3);
  const fetched = [];
  const get = async (url) => {
    fetched.push(url);
    const bytes = readFileSync(join(dir, url));
    assert.ok(bytes.length <= 25 * 1024 * 1024);
    return { ok: true, arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length) };
  };
  const whole = Buffer.from(await fetchPack(parts, get));
  assert.deepEqual(fetched, ["./pack/0", "./pack/1", "./pack/2"]);
  assert.ok(whole.equals(pack));
});

test("a missing part fails with its number", async () => {
  const get = async (url) => (url === "./pack/1" ? { ok: false, status: 404 } : { ok: true, arrayBuffer: async () => new ArrayBuffer(1) });
  await assert.rejects(fetchPack(2, get), /part 1: HTTP 404/);
  await assert.rejects(fetchPack(0, get), /no parts/);
});
