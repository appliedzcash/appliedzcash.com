// Tests of the scan in scripts/testnet-scan.js, with a fake page, a fake demo crate and a fake server.
// Run: node --test "tools/*.test.mjs"
import assert from "node:assert/strict";
import test from "node:test";
import { fields, frame } from "../scripts/testnet.js";
import { mountScan, TIP_EVENT } from "../scripts/testnet-scan.js";

const hex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
// The txid of the payment in block h, in explorer order: h first. The server order is the reverse, so h is last.
const txid = (h) => hex([h, ...Array.from({ length: 31 }, (_, i) => i + 1)]);
const memo = (kind, text = "", first_byte = 0) => ({ kind, text, first_byte });
const wait = (ms = 5) => new Promise((resolve) => setTimeout(resolve, ms));
const trailer = () => Object.assign(frame(new TextEncoder().encode("grpc-status: 0\r\n")), { 0: 0x80 });

// A fake server: GetBlockRange gives one block per height, and the block is the height as one byte.
// pay: a string is one Orchard payment at index 0. A list of [pool, index, amount] is several payments in one transaction.
// tx: the answer of GetTransaction for the transaction of block h: { chain, height, fail, stall, decrypt, id }.
// id: the txid that tx_id gives for the transaction. An Error is thrown. Default: txid(h).
function setup({ pay = {}, fail = {}, onScan = () => {}, stall = false, tx = {}, onTx = () => {}, label } = {}) {
  const requests = [];
  const scans = [];
  const decrypts = [];
  const asked = [];
  const aborted = { n: 0 };
  const fetchImpl = async (url, { body, signal }) => {
    const msg = fields(body.subarray(5));
    if (url.endsWith("/GetTransaction")) {
      const hash = msg[3];
      asked.push(hex(hash));
      const h = hash[hash.length - 1];
      onTx(h);
      const way = tx[h] ?? {};
      if (way.fail) throw new Error(way.fail);
      if (way.stall) await new Promise((_, no) => signal.addEventListener("abort", () => (aborted.n += 1, no(new Error("aborted")))));
      const height = way.chain === "mempool" ? [0x10, 0] : way.chain === "fork" ? [0x10, ...Array(9).fill(0xff), 0x01] : [0x10, h];
      const answer = [0x0a, 1, h, ...height];
      const chunks = [frame(Uint8Array.from(answer)), trailer()];
      let k = 0;
      const read = async () => (k < chunks.length ? { value: chunks[k++], done: false } : { done: true });
      return { ok: true, status: 200, headers: new Headers(), body: { getReader: () => ({ read, cancel: async () => {} }) } };
    }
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
      const found = !pay[height] ? [] : typeof pay[height] === "string" ? [["Orchard", 0, pay[height]]] : pay[height];
      return {
        height,
        txids: found.map(() => txid(height)),
        pools: found.map(([pool]) => pool),
        indexes: found.map(([, index]) => index),
        amounts: found.map(([, , amount]) => amount),
        addresses: found.map(([, index]) => `utest1${height}x${index}`),
      };
    },
    tx_id(data) {
      const way = tx[data[0]] ?? {};
      if (way.id instanceof Error) throw way.id;
      return way.id ?? txid(data[0]);
    },
    decrypt_tx(data, key) {
      const h = data[0];
      decrypts.push([h, key]);
      const way = tx[h]?.decrypt;
      if (way instanceof Error) throw way;
      if (way) return way;
      const found = typeof pay[h] === "string" ? [["Orchard", 0, pay[h]]] : (pay[h] ?? []);
      return { pools: found.map(([p]) => p), indexes: found.map(([, i]) => i), amounts: found.map(([, , a]) => a), addresses: found.map(() => "x"), memos: found.map(([, i]) => memo("text", `memo ${h} ${i}`)) };
    },
  };
  const el = () => ({ kids: [], text: "", append(...k) { this.kids.push(...k); }, replaceChildren() { this.kids = []; }, set textContent(v) { this.text = v; }, get textContent() { return this.text; } });
  const page = { hidden: false, on: {}, createElement: el, addEventListener: (t, fn) => (page.on[t] = fn) };
  const [list, summary] = [el(), el()];
  const clock = { delays: [], set: (fn, ms) => (clock.delays.push(ms), (clock.fn = fn), 1), clear: () => (clock.fn = null) };
  const scan = mountScan(page, demo, { list, summary, label }, fetchImpl, clock);
  const tip = (height) => page.on[TIP_EVENT]({ detail: { height } });
  const rows = () => list.kids.map((tr) => tr.kids.map((td) => (td.kids.length ? td.kids[0].text : td.text)));
  return { page, scan, tip, requests, scans, list, summary, clock, rows, asked, decrypts, get aborted() { return aborted.n; } };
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
  assert.deepEqual(rows(), [["70", "Orchard", "1.5 ZEC", "utest170x0", txid(70), "memo 70 0"]]);
  assert.equal(summary.text, "Scanned to block 100. Payments found: 1.");
});

test("a label function adds a cell after the address, and an error of the label shows in the cell", async () => {
  const label = (address) => {
    if (address === "utest172x0") throw new Error("bad address");
    return address === "utest170x0" ? "j = 3" : "Other key";
  };
  const { scan, tip, rows } = setup({ pay: { 70: "150000000", 71: "1000", 72: "2000" }, label });
  scan.setKey("uivktest1a");
  tip(100);
  await wait();
  assert.deepEqual(rows().map((row) => row.slice(3, 5)), [["utest170x0", "j = 3"], ["utest171x0", "Other key"], ["utest172x0", "bad address"]]);
  assert.equal(rows()[0].length, 7);
});

test("a label that throws a value of another type shows the value as text, and the row stays", async () => {
  const label = (address) => {
    if (address === "utest170x0") throw "bad text";
    throw null;
  };
  const { scan, tip, rows } = setup({ pay: { 70: "1000", 71: "2000" }, label });
  scan.setKey("uivktest1a");
  tip(100);
  await wait();
  assert.deepEqual(rows().map((row) => row[4]), ["bad text", "null"]);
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

const lastCell = (ctx) => ctx.rows().map((r) => r[5]);

test("a payment shows its text memo after one GetTransaction with the txid in server order", async () => {
  const ctx = setup({ pay: { 70: "150000000" } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(ctx.asked, [hex(Array.from(Buffer.from(txid(70), "hex")).reverse())]);
  assert.deepEqual(ctx.decrypts, [[70, "uivktest1a"]]);
  assert.deepEqual(lastCell(ctx), ["memo 70 0"]);
});

test("two payments in one transaction make one GetTransaction and show their memos in order", async () => {
  const ctx = setup({ pay: { 70: [["Orchard", 1, "5"], ["Ironwood", 0, "7"]] } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.asked.length, 1);
  assert.deepEqual(lastCell(ctx), ["memo 70 1", "memo 70 0"]);
});

test("a memo with HTML stays text", async () => {
  const bad = '<img src=x onerror="alert(1)">';
  const ctx = setup({ pay: { 70: "1" }, tx: { 70: { decrypt: { pools: ["Orchard"], indexes: [0], amounts: ["1"], addresses: ["x"], memos: [memo("text", bad)] } } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(lastCell(ctx), [bad]);
  const td = ctx.list.kids[0].kids[5];
  assert.equal(td.kids.length, 0); // the cell has no appended child, and its text is the memo as given
});

test("the memo kinds that are not text show a label", async () => {
  const kinds = [[memo("no-memo", "", 0xf6), "No memo"], [memo("text", ""), "Empty text"], [memo("arbitrary", "", 0xf7), "arbitrary, first byte f7"], [memo("reserved", "", 0xff), "reserved, first byte ff"]];
  for (const [view, label] of kinds) {
    const ctx = setup({ pay: { 70: "1" }, tx: { 70: { decrypt: { pools: ["Orchard"], indexes: [0], amounts: ["1"], addresses: ["x"], memos: [view] } } } });
    ctx.scan.setKey("uivktest1a");
    ctx.tip(100);
    await wait();
    assert.deepEqual(lastCell(ctx), [label]);
  }
});

test("a pool, index or amount that differs from the block shows the mismatch text", async () => {
  const wrong = [["Ironwood", 0, "1"], ["Orchard", 1, "1"], ["Orchard", 0, "2"]];
  for (const [pool, index, amount] of wrong) {
    const decrypt = { pools: [pool], indexes: [index], amounts: [amount], addresses: ["x"], memos: [memo("text", "other")] };
    const ctx = setup({ pay: { 70: "1" }, tx: { 70: { decrypt } } });
    ctx.scan.setKey("uivktest1a");
    ctx.tip(100);
    await wait();
    assert.deepEqual(lastCell(ctx), ["The note of the transaction and the payment of the block are different. Thus, the memo is not shown."]);
  }
});

test("the join uses the index, not the order of the notes", async () => {
  const decrypt = { pools: ["Ironwood", "Orchard"], indexes: [0, 1], amounts: ["7", "5"], addresses: ["x", "x"], memos: [memo("text", "b"), memo("text", "a")] };
  const ctx = setup({ pay: { 70: [["Orchard", 1, "5"], ["Ironwood", 0, "7"]] }, tx: { 70: { decrypt } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(lastCell(ctx), ["a", "b"]);
});

test("no transaction from the server leaves the row, shows the reason, and the scan goes on", async () => {
  const ctx = setup({ pay: { 70: "1", 71: "1" }, tx: { 70: { fail: "offline" } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(lastCell(ctx), ["No transaction from Testnet: offline", "memo 71 0"]);
  assert.equal(ctx.summary.text, "Scanned to block 100. Payments found: 2.");
});

test("a transaction that stalls is cut by the timer and shows no answer", async () => {
  const ctx = setup({ pay: { 70: "1" }, tx: { 70: { stall: true } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  ctx.clock.fn();
  await wait();
  assert.deepEqual(lastCell(ctx), ["No answer from Testnet for this transaction."]);
});

test("a transaction in the mempool or on a fork shows its text", async () => {
  const mem = setup({ pay: { 70: "1" }, tx: { 70: { chain: "mempool" } } });
  mem.scan.setKey("uivktest1a");
  mem.tip(100);
  await wait();
  assert.deepEqual(lastCell(mem), ["The transaction is in the mempool. Thus, the memo is unread."]);
  const fork = setup({ pay: { 70: "1" }, tx: { 70: { chain: "fork" } } });
  fork.scan.setKey("uivktest1a");
  fork.tip(100);
  await wait();
  assert.deepEqual(lastCell(fork), ["The transaction is on a fork. Thus, no memo is read."]);
});

test("a transaction with another txid and the same pool, index and amount shows no memo", async () => {
  const ctx = setup({ pay: { 70: "1" }, tx: { 70: { id: txid(71) } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(lastCell(ctx), ["The server gave a transaction with another txid. Thus, the demo shows no memo."]);
  assert.equal(ctx.decrypts.length, 0);
});

test("a txid error shows in the cell", async () => {
  const ctx = setup({ pay: { 70: "1" }, tx: { 70: { id: new Error("The transaction is cut.") } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(lastCell(ctx), ["No memo is read: The transaction is cut."]);
  assert.equal(ctx.decrypts.length, 0);
});

test("a decrypt error shows in the cell", async () => {
  const ctx = setup({ pay: { 70: "1" }, tx: { 70: { decrypt: new Error("The transaction is invalid.") } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(lastCell(ctx), ["No memo is read: The transaction is invalid."]);
});

test("a new key while a transaction is asked puts no memo in the new list", async () => {
  const ctx = setup({ pay: { 70: "1", 90: "1" }, onTx: (h) => h === 70 && ctx.scan.setKey("uivktest1b") });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.deepEqual(ctx.decrypts.filter(([, key]) => key === "uivktest1a"), []);
  assert.deepEqual(ctx.rows().map((r) => r[0]), ["70", "90"]); // the rows of the new key
  assert.ok(ctx.decrypts.every(([, key]) => key === "uivktest1b"));
  assert.equal(ctx.decrypts.length, 2); // the new pass reads each transaction one time, the old pass reads none
});

test("a hidden page asks for no transaction, and a visible page asks for it then", async () => {
  const ctx = setup({ pay: { 70: "1" }, onScan: (h) => h === 70 && (ctx.page.hidden = true) });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.asked.length, 0);
  assert.deepEqual(lastCell(ctx), ["Waiting for the transaction."]);
  ctx.page.hidden = false;
  ctx.tip(101);
  await wait();
  assert.equal(ctx.asked.length, 1);
  assert.deepEqual(lastCell(ctx), ["memo 70 0"]);
});

test("a hidden page at the last block, then visible with the same tip, asks for the transaction", async () => {
  const ctx = setup({ pay: { 100: "1" }, onScan: (h) => h === 100 && (ctx.page.hidden = true) });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.asked.length, 0);
  ctx.page.hidden = false;
  ctx.tip(100); // the same height
  await wait();
  assert.equal(ctx.asked.length, 1);
  assert.deepEqual(lastCell(ctx), ["memo 100 0"]);
});

test("two payments of one pool in one transaction are joined by their indexes", async () => {
  const decrypt = { pools: ["Orchard", "Orchard"], indexes: [1, 0], amounts: ["5", "5"], addresses: ["x", "x"], memos: [memo("text", "i1"), memo("text", "i0")] };
  const ctx = setup({ pay: { 70: [["Orchard", 0, "5"], ["Orchard", 1, "5"]] }, tx: { 70: { decrypt } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.asked.length, 1);
  assert.deepEqual(lastCell(ctx), ["i0", "i1"]);
});

test("a new key cuts the fetch that is in flight", async () => {
  const ctx = setup({ pay: { 70: "1" }, tx: { 70: { stall: true } } });
  ctx.scan.setKey("uivktest1a");
  ctx.tip(100);
  await wait();
  assert.equal(ctx.asked.length, 1);
  ctx.scan.setKey("uivktest1b");
  await wait();
  assert.ok(ctx.aborted >= 1);
});
