import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { brotliCompressSync, constants, gzipSync } from "node:zlib";

const tool = readFileSync(new URL("../../cache/web/page/unpack.wasm", import.meta.url));
const files = { "unpack.bin": gzipSync(tool) };
let piece = 7001;
globalThis.fetch = async (url) => {
  const all = files[url.pathname.split("/").at(-1)];
  if (!all) return new Response("", { status: 404 });
  const count = Math.ceil(all.length / piece);
  const pieces = Array.from({ length: count }, (_, k) => all.subarray(k * piece, (k + 1) * piece));
  const start = (to) => { pieces.forEach((p) => to.enqueue(new Uint8Array(p))); to.close(); };
  return new Response(new ReadableStream({ start }), { headers: { "Content-Length": all.length } });
};
const { Unpacked } = await import("./draw/page/unpack.js");
const params = { [constants.BROTLI_PARAM_LGWIN]: 24, [constants.BROTLI_PARAM_QUALITY]: 5 };
const PARTS = Array.from({ length: 40 }, (_, k) => Buffer.from([...tool.subarray(0, 90000)].map((b) => b ^ k)));
const text = Buffer.concat(PARTS);
const got = async (name, tell) => {
  const one = new Unpacked(name, "application/wasm", tell);
  const all = one.answer.then((a) => a.arrayBuffer());
  return Buffer.from(await all.catch((error) => { throw one.wrong ?? error; }));
};

test("what was packed comes out again, piece by piece, with its progress", async () => {
  files["a.bin"] = brotliCompressSync(text, { params });
  const told = [];
  assert.ok((await got("a.bin", (...sum) => told.push(sum))).equals(text));
  assert.deepEqual(told.at(-1), [files["a.bin"].length, files["a.bin"].length]);
  assert.ok(told.length > 3);
});
test("a program is compiled while it still comes", async () => {
  files["b.bin"] = brotliCompressSync(tool, { params });
  const { answer } = new Unpacked("b.bin", "application/wasm");
  assert.ok((await WebAssembly.compileStreaming(answer)) instanceof WebAssembly.Module);
});
test("a file that is damaged, cut off or missing gets a sentence", async () => {
  const whole = brotliCompressSync(text, { params });
  files["c.bin"] = Buffer.from("This is no program");
  files["d.bin"] = whole.subarray(0, whole.length >> 1);
  await assert.rejects(got("c.bin"), /The file c.bin is not the right one/);
  await assert.rejects(got("d.bin"), /The file d.bin is not the right one/);
  await assert.rejects(got("e.bin"), /The file e.bin could not be loaded/);
});
test("a piece for which the memory of the decoder has to grow comes through whole", async () => {
  const all = Buffer.concat(PARTS.map((part) => gzipSync(part)));
  files["f.bin"] = brotliCompressSync(all, { params });
  piece = files["f.bin"].length;
  assert.ok(piece > 1 << 19, `${piece}`);
  assert.ok((await got("f.bin")).equals(all));
});
