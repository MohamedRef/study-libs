// The web build's content pack, served as numbered parts (`pack/0`, `pack/1`,
// ...) because a static-assets Worker refuses any file over 25 MiB.
// `split-pack.py` writes them; this joins them back into one ArrayBuffer.
export async function fetchPack(parts, get = fetch) {
  if (!Number.isInteger(parts) || parts < 1) throw new Error("content pack: no parts");
  const chunks = await Promise.all(
    Array.from({ length: parts }, async (_, i) => {
      const r = await get(`./pack/${i}`);
      if (!r.ok) throw new Error(`content pack part ${i}: HTTP ${r.status}`);
      return new Uint8Array(await r.arrayBuffer());
    }),
  );
  const whole = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
  let at = 0;
  for (const c of chunks) {
    whole.set(c, at);
    at += c.length;
  }
  return whole.buffer;
}
