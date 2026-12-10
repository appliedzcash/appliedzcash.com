// Tests of the scan in scripts/testnet-scan.js, with a fake page, a fake demo crate and a fake server.
// Run: node --test "tools/*.test.mjs"
import assert from "node:assert/strict";
import test from "node:test";
import { fields, frame } from "../scripts/testnet.js";
import { mountScan, TIP_EVENT } from "../scripts/testnet-scan.js";

const wait = (ms = 5) => new Promise((resolve) => setTimeout(resolve, ms));
const trailer = () => Object.assign(frame(new TextEncoder().encode("grpc-status: 0\r\n")), { 0: 0x80 });

// A fake server: GetBlockRange gives one block per height, and the block is the height as one byte.
function setup({ pay = {}, fail = {}, onScan = () => {}, stall = false } = {}) {
  const requests = [];
  const scans = [];
  const fetchImpl = async (url, { body, signal }) => {
    const msg = fields(body.subarray(5));
    const [start, end] = [fields(msg[1])[1], fields(msg[2])[1]].map(Number);
    requests.push([start, end]);
    const chunks = [];
    for (let h = start; h <= end; h += 1) chunks.push(frame(Uint8Array.of(h)));
    chunks.push(trailer());
    let i = 0;
    const read = async () => {
      if (stall && i >= 2) return new Promise((_, no) => signal.addEventListener("abort", () => no(new Error("aborted")))); // the server stops after 2 blocks
      return i < chunks.length ? { value: chunks[i++], done: false } : { done: true };
    };
    return { ok: true, status: 200, headers: new Headers(), body: { getReader: () => ({ read, cancel: async () => {} }) } };
  };
  const demo = {
    scan_block(block, key) {
      const height = block[0];
      scans.push([height, key]);
      onScan(height);
      if (fail[height]) throw new Error(fail[height]);
      const one = pay[height] ? [1] : [];
      return { height, txids: one.map(() => `tx${height}`), pools: one.map(() => "Orchard"), amounts: one.map(() => pay[height]), addresses: one.map(() => `utest1${height}`) };
    },
  };
  const el = () => ({ kids: [], text: "", append(...k) { this.kids.push(...k); }, replaceChildren() { this.kids = []; }, set textContent(v) { this.text = v; }, get textContent() { return this.text; } });
  const page = { hidden: false, on: {}, createElement: el, addEventListener: (t, fn) => (page.on[t] = fn) };
  const [list, summary] = [el(), el()];
  const clock = { delays: [], set: (fn, ms) => (clock.delays.push(ms), (clock.fn = fn), 1), clear: () => (clock.fn = null) };
  const scan = mountScan(page, demo, { list, summary }, fetchImpl, clock);
  const tip = (height) => page.on[TIP_EVENT]({ detail: { height } });
  const rows = () => list.kids.map((tr) => tr.kids.map((td) => (td.kids.length ? td.kids[0].text : td.text)));
  return { page, scan, tip, requests, scans, list, summary, clock, rows };
}

test("no request and no scan before a height arrives", async () => {
  const { scan, requests, scans } = setup();
  scan.setKey("uivktest1a");
  await wait();
  assert.deepEqual([requests.length, scans.length], [0, 0]);
});

test("the window starts at the tip minus 39 and each block is one scan_block call", async () => {
  const { scan, tip, requests, scans } = setup();
  scan.setKey("uivktest1a");
  tip(100);
  await wait();
  assert.deepEqual(requests, [[61, 100]]);
  assert.deepEqual(scans.map(([h]) => h), Array.from({ length: 40 }, (_, i) => 61 + i));
  assert.ok(scans.every(([, key]) => key === "uivktest1a"));
});

test("the list shows height, pool, amount in ZEC, address and txid", async () => {
  const { scan, tip, rows, summary } = setup({ pay: { 70: "150000000" } });
  scan.setKey("uivktest1a");
  tip(100);
  await wait();
  assert.deepEqual(rows(), [["70", "Orchard", "1.5 ZEC", "utest170", "tx70"]]);
  assert.equal(summary.text, "Scanned to block 100. Payments found: 1.");
});

test("a new height scans the new blocks only", async () => {
  const { scan, tip, requests, scans } = setup();
  scan.setKey("uivktest1a");
  tip(100);
  await wait();
  tip(102);
  await wait();
  assert.deepEqual(requests, [[61, 100], [101, 102]]);
  assert.equal(scans.length, 42);
});

test("a hidden page stops the scan, and a visible page goes on with the next block", async () => {
  const seen = [];
  const again = setup({ onScan: (h) => { seen.push(h); if (h === 65) again.page.hidden = true; } });
  again.scan.setKey("uivktest1a");
  again.tip(100);
  await wait();
  assert.deepEqual(seen, [61, 62, 63, 64, 65]);
  again.tip(101); // the page is still hidden
  await wait();
  assert.equal(seen.length, 5);
  again.page.hidden = false;
  again.tip(101);
  await wait();
  assert.deepEqual(seen.slice(5), Array.from({ length: 36 }, (_, i) => 66 + i));
  assert.equal(new Set(seen).size, seen.length); // no block twice
});

test("a block error is reported, and the scan goes on with the next block", async () => {
  const { scan, tip, scans, summary, rows } = setup({ fail: { 63: "The compact block is not valid." }, pay: { 64: "1" } });
  scan.setKey("uivktest1a");
  tip(70);
  await wait();
  assert.match(summary.text, /Scanned to block 70\. Payments found: 1\. Block 63: The compact block is not valid\.$/);
  assert.equal(scans.length, 40); // blocks 31 to 70
  assert.equal(rows().length, 1);
});

test("a new key clears the list and scans the window again", async () => {
  const { scan, tip, scans, rows, requests } = setup({ pay: { 90: "1" } });
  scan.setKey("uivktest1a");
  tip(100);
  await wait();
  assert.equal(rows().length, 1);
  scan.setKey("uivktest1b");
  assert.equal(rows().length, 0);
  await wait();
  assert.deepEqual(requests, [[61, 100], [61, 100]]);
  assert.equal(scans.filter(([, key]) => key === "uivktest1b").length, 40);
  assert.equal(rows().length, 1);
  scan.setKey(null);
  assert.equal(rows().length, 0);
});

test("a key that changes in the middle of a pass ends that pass at once", async () => {
  const ctx = setup({ pay: { 90: "1" }, onScan: (h) => h === 65 && ctx.scan.setKey("uivktest1b") });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  const after = ctx.scans.slice(ctx.scans.findIndex(([h]) => h === 65) + 1);
  assert.equal(after[0][1], "uivktest1b");
  assert.ok(after.every(([, key]) => key === "uivktest1b")); // no block of the old pass is scanned
  assert.deepEqual(ctx.requests, [[61, 100], [61, 100]]);
  assert.equal(ctx.rows().length, 1);
});

test("a stream that stops is cut by the timer, the error shows, and the next height tries again", async () => {
  const ctx = setup({ stall: true });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.scans.length, 2);
  assert.deepEqual(ctx.clock.delays, [30000, 30000, 30000]); // armed at the start, then again after each of the 2 blocks
  ctx.clock.fn(); // the timer ends
  await wait();
  assert.match(ctx.summary.text, /No answer from Testnet/);
  ctx.tip(101);
  await wait();
  assert.deepEqual(ctx.requests, [[61, 100], [63, 101]]);
});

test("a new key while the page is hidden opens no request, and a height when visible starts the scan", async () => {
  const ctx = setup();
  ctx.tip(100);
  ctx.page.hidden = true;
  ctx.scan.setKey("uivktest1a");
  await wait();
  assert.equal(ctx.requests.length, 0);
  ctx.page.hidden = false;
  ctx.tip(100);
  await wait();
  assert.deepEqual(ctx.requests, [[61, 100]]);
});

test("a null key in the middle of a pass stops the scan, leaves the list empty and no timer armed", async () => {
  const ctx = setup({ pay: { 62: "1" }, onScan: (h) => h === 65 && ctx.scan.setKey(null) });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.scans.length, 5);
  assert.equal(ctx.rows().length, 0);
  assert.equal(ctx.clock.fn, null); // the pass ended, so the stall timer is cleared
});
