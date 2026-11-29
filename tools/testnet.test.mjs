// Tests of the gRPC-web requests and answers in scripts/testnet.js, against fixed bytes.
// Run: node --test "tools/*.test.mjs"
import assert from "node:assert/strict";
import test from "node:test";
import { blockRange, blocks, call, fields, frame, latestBlock, transaction, txFilter } from "../scripts/testnet.js";

const hex = (bytes) => Buffer.from(bytes).toString("hex");
const URL = "https://example.test";
const TIP = frame(Uint8Array.of(0x08, 0xac, 0x02)); // BlockID with height 300

test("frame: a flag byte 0, a 4-byte big-endian length, then the message", () => {
  assert.equal(hex(frame(Uint8Array.of(1, 2, 3))), "0000000003010203");
  assert.equal(hex(frame(new Uint8Array(0))), "0000000000");
});

test("GetLatestBlock sends an empty ChainSpec and reads the height", async () => {
  let sent;
  const tip = await latestBlock(URL + "/", async (url, init) => {
    sent = { url, body: init.body, headers: init.headers };
    return answer([TIP, trailer("0")]);
  });
  assert.equal(sent.url, `${URL}/cash.z.wallet.sdk.rpc.CompactTxStreamer/GetLatestBlock`);
  assert.equal(hex(sent.body), "0000000000");
  assert.equal(sent.headers["content-type"], "application/grpc-web+proto");
  assert.equal(sent.headers["x-grpc-web"], "1");
  assert.equal(tip.height, 300);
});

test("BlockRange: two BlockIDs, field 1 and field 2, heights as varints", () => {
  assert.equal(hex(blockRange(1, 3)), "0a02080112020803");
  // 4,658,536 = 0x471568, the varint e8 aa 9c 02.
  assert.equal(hex(blockRange(4658536, 4658538)), "0a0508e8aa9c02" + "120508eaaa9c02");
});

test("TxFilter: the hash is field 3", () => {
  const hash = Uint8Array.from({ length: 32 }, (_, i) => i);
  assert.equal(hex(txFilter(hash)), "1a20" + hex(hash));
});

test("GetTransaction sends the TxFilter and reads data and height", async () => {
  let body;
  const tx = await transaction(Uint8Array.of(9, 8), URL, async (_url, init) => {
    body = init.body;
    return answer([frame(Uint8Array.of(0x0a, 2, 0xaa, 0xbb, 0x10, 7)), trailer("0")]);
  });
  assert.equal(hex(body), "00000000041a020908");
  assert.equal(hex(tx.data), "aabb");
  assert.equal(tx.height, 7);
  assert.equal(tx.chain, "main");
});

test("GetTransaction: height 0 is the mempool, and the fork sentinel stays a fork", async () => {
  const one = async (...bytes) => transaction(Uint8Array.of(1), URL, async () => answer([frame(Uint8Array.of(0x0a, 0, ...bytes)), trailer("0")]));
  assert.deepEqual(await one(), { data: new Uint8Array(0), height: 0, chain: "mempool" });
  // 0xffffffffffffffff as a varint: nine bytes of 0xff and a 0x01.
  const fork = await one(0x10, ...Array(9).fill(0xff), 0x01);
  assert.deepEqual([fork.height, fork.chain], [null, "fork"]);
});

test("fields reads a varint and a bytes field", () => {
  const f = fields(Uint8Array.of(0x08, 0x96, 0x01, 0x12, 2, 0xde, 0xad));
  assert.equal(f[1], 150n);
  assert.equal(hex(f[2]), "dead");
  assert.throws(() => fields(Uint8Array.of(0x12, 5, 1)), /past the message/);
});

test("call: a stream split in one-byte chunks yields each message", async () => {
  const chunks = [...concat([frame(Uint8Array.of(1)), frame(Uint8Array.of(2, 3)), trailer("0")])].map((b) => Uint8Array.of(b));
  assert.deepEqual(await collect(answer(chunks)), [[1], [2, 3]]);
});

test("call: Trailers-Only, an empty body with the status in the headers", async () => {
  assert.deepEqual(await collect(answer([], { "grpc-status": "0" })), []);
  await assert.rejects(collect(answer([], { "grpc-status": "14", "grpc-message": "down" })), /grpc-status 14 down/);
  const res = answer([], { "grpc-status": "14" });
  await assert.rejects(collect(res), /grpc-status 14/);
  assert.equal(res.bodyCancelled, 1);
});

test("call: each failure is an error", async () => {
  await assert.rejects(collect({ ok: false, status: 415 }), /HTTP 415/);
  const bad = Object.assign(answer([]), { ok: false, status: 503 });
  await assert.rejects(collect(bad), /HTTP 503/);
  assert.equal(bad.bodyCancelled, 1);
  await assert.rejects(collect(answer([trailer("14")])), /grpc-status 14/);
  await assert.rejects(collect(answer([frame(Uint8Array.of(1))])), /ended with no status/);
  await assert.rejects(collect(answer([frame(Uint8Array.of(1, 2, 3)).subarray(0, 6)])), /inside a message/);
  const noStatus = frame(new TextEncoder().encode("x"));
  noStatus[0] = 0x80;
  await assert.rejects(collect(answer([noStatus])), /trailer with no status/);
  const compressed = frame(Uint8Array.of(1));
  compressed[0] = 1;
  await assert.rejects(collect(answer([compressed, trailer("0")])), /compressed/);
});

test("a non-zero trailer after a message is an error, also for a one-answer call", async () => {
  await assert.rejects(collect(answer([frame(Uint8Array.of(1)), trailer("2")])), /grpc-status 2/);
  // Another field with the name "x-grpc-status" must not hide the real status, or stand for it.
  const two = frame(new TextEncoder().encode("x-grpc-status: 0\r\ngrpc-status: 14\r\n"));
  two[0] = 0x80;
  await assert.rejects(collect(answer([two])), /grpc-status 14/);
  const only = frame(new TextEncoder().encode("x-grpc-status: 0\r\n"));
  only[0] = 0x80;
  await assert.rejects(collect(answer([only])), /trailer with no status/);
  await assert.rejects(latestBlock(URL, async () => answer([TIP, trailer("2")])), /grpc-status 2/);
});

test("a caller that stops early closes the stream", async () => {
  const res = answer([frame(Uint8Array.of(1)), frame(Uint8Array.of(2)), trailer("0")]);
  for await (const _ of blocks(1, 2, URL, async () => res)) break;
  assert.equal(res.cancelled, 1);
});

test("latestBlock: an answer with no height is an error", async () => {
  await assert.rejects(latestBlock(URL, async () => answer([frame(new Uint8Array(0)), trailer("0")])), /no height/);
});

// A trailer frame: flag 0x80, then the text "grpc-status: N".
function trailer(status) {
  const out = frame(new TextEncoder().encode(`grpc-status: ${status}\r\n`));
  out[0] = 0x80;
  return out;
}
const concat = (parts) => Uint8Array.from(parts.flatMap((p) => [...p]));
async function collect(res) {
  const got = [];
  for await (const m of call(URL, "M", [], async () => res)) got.push([...m]);
  return got;
}
// A fetch answer. `cancelled` counts the calls of reader.cancel().
function answer(chunks, headers = {}) {
  let i = 0;
  const res = {
    ok: true,
    status: 200,
    headers: new Headers(headers),
    cancelled: 0,
    bodyCancelled: 0,
    body: {
      cancel: async () => void res.bodyCancelled++,
      getReader: () => ({
        read: async () => (i < chunks.length ? { value: chunks[i++], done: false } : { done: true }),
        cancel: async () => void res.cancelled++,
      }),
    },
  };
  return res;
}
