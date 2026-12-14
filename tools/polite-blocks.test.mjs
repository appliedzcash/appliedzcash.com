// Tests of the Testnet block count in scripts/polite-blocks.js, with a fake page, a fake demo crate and a fake server.
// Run: node --test "tools/*.test.mjs"
import assert from "node:assert/strict";
import test from "node:test";
import { fields, frame } from "../scripts/testnet.js";
import { TIP_EVENT } from "../scripts/testnet-scan.js";
import { COMPACT_ACTION_BYTES, bytes, mountBlocks } from "../scripts/polite-blocks.js";

const wait = (ms = 5) => new Promise((resolve) => setTimeout(resolve, ms));
const trailer = () => Object.assign(frame(new TextEncoder().encode("grpc-status: 0\r\n")), { 0: 0x80 });
const le32 = (h) => Uint8Array.of(h & 255, (h >> 8) & 255, (h >> 16) & 255, h >>> 24);

// A fake server: GetBlockRange gives one block per height, and the block is the height in 4 bytes.
// acts(h): [Orchard, Ironwood] of block h. serve(start, end): the heights that the server sends. fail: an error of fetch.
// stall: the server stops after 2 blocks. throws[h]: the value that block_actions throws for block h.
function setup({ acts = () => [2, 1], serve, fail, stall = false, throws = {}, onCount = () => {} } = {}) {
  const requests = [];
  const counted = [];
  const fetchImpl = async (url, { body, signal }) => {
    if (fail !== undefined) throw fail;
    const msg = fields(body.subarray(5));
    const [start, end] = [fields(msg[1])[1], fields(msg[2])[1]].map(Number);
    requests.push([start, end]);
    const heights = serve ? serve(start, end) : Array.from({ length: end - start + 1 }, (_, i) => start + i);
    const chunks = [...heights.map((h) => frame(le32(h))), trailer()];
    let i = 0;
    const read = async () => {
      if (stall && i >= 2) return new Promise((_, no) => signal.addEventListener("abort", () => no(new Error("aborted"))));
      return i < chunks.length ? { value: chunks[i++], done: false } : { done: true };
    };
    return { ok: true, status: 200, headers: new Headers(), body: { getReader: () => ({ read, cancel: async () => {} }) } };
  };
  const demo = {
    block_actions(block) {
      const height = new DataView(block.buffer, block.byteOffset).getUint32(0, true);
      counted.push(height);
      onCount(height);
      if (height in throws) throw throws[height];
      const [orchard_actions, ironwood_actions] = acts(height);
      return { height, orchard_actions, ironwood_actions };
    },
  };
  const el = () => ({
    kids: [], text: "", parent: null,
    append(...k) { for (const kid of k) kid.parent = this; this.kids.push(...k); },
    replaceChildren() { this.kids = []; },
    remove() { this.parent.kids = this.parent.kids.filter((kid) => kid !== this); },
    set textContent(v) { this.text = v; }, get textContent() { return this.text; },
  });
  const page = { hidden: false, on: {}, createElement: el, addEventListener: (t, fn) => (page.on[t] = fn) };
  const [list, summary] = [el(), el()];
  const clock = { delays: [], set: (fn, ms) => (clock.delays.push(ms), (clock.fn = fn), 1), clear: () => (clock.fn = null) };
  mountBlocks(page, demo, { list, summary }, fetchImpl, clock);
  const tip = (height) => page.on[TIP_EVENT]({ detail: { height } });
  const rows = () => list.kids.map((tr) => tr.kids.map((td) => td.text));
  return { page, tip, requests, counted, rows, summary, clock };
}
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);

test("no request before a height arrives", async () => {
  const { requests, summary } = setup();
  await wait();
  assert.deepEqual([requests.length, summary.text], [0, ""]);
});

test("the window is the tip and the 39 blocks before it, with one block_actions call each", async () => {
  const { tip, requests, counted } = setup();
  tip(3_700_100);
  await wait();
  assert.deepEqual(requests, [[3_700_061, 3_700_100]]);
  assert.deepEqual(counted, range(3_700_061, 3_700_100));
});

test("a tip below 40 starts the window at block 1, as the scan of testnet-scan.js does", async () => {
  for (const [height, want] of [[1, [[1, 1]]], [2, [[1, 2]]], [39, [[1, 39]]], [40, [[1, 40]]], [41, [[2, 41]]]]) {
    const { tip, requests } = setup();
    tip(height);
    await wait();
    assert.deepEqual(requests, want, `tip ${height}`);
  }
});

test("each row has the height, the two pools, the total and the share of 330", async () => {
  const acts = (h) => ({ 1: [0, 0], 2: [1, 0], 3: [200, 130], 4: [200, 131], 5: [1000, 2000] })[h];
  const { tip, rows } = setup({ acts });
  tip(5);
  await wait();
  assert.deepEqual(rows(), [
    ["1", "0", "0", "0", "0%"],
    ["2", "1", "0", "1", "0.3%"],
    ["3", "200", "130", "330", "100%"],
    ["4", "200", "131", "331", "100.3%"],
    ["5", "1,000", "2,000", "3,000", "909.1%"],
  ]);
});

test("the summary has the total, the mean and the download of the blocks in the table", async () => {
  const { tip, summary } = setup({ acts: (h) => [h % 2 ? 20 : 0, 5] }); // 20 odd blocks of 25, 20 even blocks of 5
  tip(100);
  await wait();
  // 20 × 25 + 20 × 5 = 600 actions, 600 / 40 = 15, 600 × 148 = 88,800 bytes
  assert.equal(summary.text, "Blocks 61 to 100 have 600 actions. The mean is 15 actions in each block. A light wallet downloads 88.8 kB for these actions.");
});

test("a window of empty blocks has a mean of 0", async () => {
  const { tip, summary } = setup({ acts: () => [0, 0] });
  tip(40);
  await wait();
  assert.equal(summary.text, "Blocks 1 to 40 have 0 actions. The mean is 0 actions in each block. A light wallet downloads 0 bytes for these actions.");
});

test("a new height counts the new blocks only, the table keeps 40 rows, and the same height does nothing", async () => {
  const { tip, requests, counted, rows, summary } = setup();
  tip(100);
  await wait();
  tip(102);
  await wait();
  tip(102);
  await wait();
  assert.deepEqual(requests, [[61, 100], [101, 102]]);
  assert.equal(counted.length, 42);
  assert.deepEqual(rows().map((r) => Number(r[0])), range(63, 102));
  assert.match(summary.text, /^Blocks 63 to 102 have 120 actions\./);
});

test("a lower height starts the window again, with no row twice", async () => {
  const { tip, requests, rows } = setup();
  tip(100);
  await wait();
  tip(90);
  await wait();
  assert.deepEqual(requests, [[61, 100], [51, 90]]);
  assert.deepEqual(rows().map((r) => Number(r[0])), range(51, 90));
});

test("a hidden page stops the count after the block in work, and a visible page goes on with the next block", async () => {
  const again = setup({ onCount: (h) => h === 65 && (again.page.hidden = true) });
  again.tip(100);
  await wait();
  assert.deepEqual(again.counted, range(61, 65));
  again.tip(101); // the page is still hidden
  await wait();
  assert.equal(again.counted.length, 5);
  again.page.hidden = false;
  again.tip(101);
  await wait();
  assert.deepEqual(again.counted.slice(5), range(66, 101));
});

test("after a hidden page, a far height counts the last 40 blocks only", async () => {
  const { page, tip, requests, rows, summary } = setup();
  tip(100);
  await wait();
  page.hidden = true;
  tip(1000);
  await wait();
  page.hidden = false;
  tip(1000);
  await wait();
  assert.deepEqual(requests, [[61, 100], [961, 1000]]);
  assert.deepEqual(rows().map((r) => Number(r[0].replace(/,/g, ""))), range(961, 1000));
  assert.match(summary.text, /^Blocks 961 to 1,000 have 120 actions\./);
});

test("an error of one block is in the summary, and the count goes on", async () => {
  const { tip, rows, summary } = setup({ throws: { 70: new Error("bad block"), 80: "bad text", 90: null } });
  tip(100);
  await wait();
  assert.equal(rows().length, 37);
  assert.match(summary.text, /^Blocks 61 to 100 have 111 actions\. .* Block 90: null$/);
});

test("a block out of the asked range is not counted, and a block sent two times is counted one time", async () => {
  for (const [last, text] of [[150, "The server sent block 150, out of the range 61 to 100. The demo skips it."], [99, "The server sent block 99 two times. The demo counts it one time."]]) {
    const { tip, rows, summary } = setup({ serve: (start, end) => [start, start, ...range(start + 1, end - 1), last] });
    tip(100);
    await wait();
    assert.deepEqual(rows().map((r) => Number(r[0])), range(61, 99), `last ${last}`);
    assert.ok(summary.text.endsWith(` ${text}`), summary.text);
  }
});

test("a stalled stream is cut, and the summary names Testnet", async () => {
  const { tip, clock, rows, summary } = setup({ stall: true });
  tip(100);
  await wait();
  assert.ok(clock.delays.length > 0 && clock.delays.every((ms) => ms === 30_000), String(clock.delays));
  clock.fn();
  await wait();
  assert.equal(rows().length, 2);
  assert.equal(summary.text, "Blocks 61 to 62 have 6 actions. The mean is 3 actions in each block. A light wallet downloads 888 bytes for these actions. No answer from Testnet. The demo tries again with the next block height.");
});

test("an error of the connection is in the summary, also when it is not an Error", async () => {
  for (const [fail, text] of [[new TypeError("Failed to fetch"), "Testnet: Failed to fetch"], ["offline", "Testnet: offline"]]) {
    const { tip, rows, summary } = setup({ fail });
    tip(100);
    await wait();
    assert.deepEqual([rows().length, summary.text], [0, text]);
  }
});

test("the calculator still gives the download of the tutorial steps", () => {
  assert.equal(COMPACT_ACTION_BYTES, 148);
  assert.deepEqual([76_032, 6_912, 288].map((actions) => bytes(actions * COMPACT_ACTION_BYTES)), ["11.3 MB", "1.02 MB", "42.6 kB"]);
});
