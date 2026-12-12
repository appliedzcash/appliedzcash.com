// The scan of a demo: the payments to one UIVK in the last 40 blocks of Testnet, then in each new block.
// It starts when the Testnet control (testnet-pill.js) has a block height, so there is no request before a click.
// The control has the connection and the page visibility. It sends "testnet-tip" with each height that it gets.
// A hidden page stops the scan after the block in work. A visible page makes the control send a height, and the scan
// goes on from the next block. Each block is one call of scan_block. The scan runs on the main thread. Nothing is stored.
// After the blocks, the full transaction of each payment is asked from the server (GetTransaction), and the memo is
// shown. Thus, the server learns which transactions are asked. A payment is joined to its note by the txid, the pool
// and the index of the action, and the amount is checked. The txid of the transaction from the server is calculated
// and compared with the txid of the payment. The demo does not calculate the txid of a v6 transaction. Thus, the demo puts
// a note after the memo of a v6 transaction. The note tells you that the demo does not check the txid of this transaction.

import { ENDPOINT, blocks, transaction } from "./testnet.js";
import { formatZec } from "./values.js";

export const WINDOW = 40;
export const TIP_EVENT = "testnet-tip";
const STALL_MS = 30000; // a stream with no block for this long is cut, in line with the poll of the control
const timers = { set: (fn, ms) => setTimeout(fn, ms), clear: (id) => clearTimeout(id) };

const WAITING = "Waiting for the transaction.";
const NO_ANSWER = "No answer from Testnet for this transaction.";
const OTHER_TX = "The server gave a transaction with another txid. Thus, the demo shows no memo.";
const UNCHECKED = " (The demo does not check the txid of a version 6 transaction.)";
const MISMATCH = "The note of the transaction and the payment of the block are different. Thus, the memo is not shown.";
const MEMPOOL = "The transaction is in the mempool. Thus, the memo is unread.";
const FORK = "The transaction is on a fork. Thus, no memo is read.";

// The server gives the txid in the order of the block. The page shows it in the reverse order, like an explorer.
const protocolOrder = (shown) => Uint8Array.from(shown.match(/../g).reverse(), (byte) => parseInt(byte, 16));

// The text of a memo cell. A text memo shows its text, and any other kind shows its name.
function memoText(view) {
  if (view.kind === "text") return view.text === "" ? "Empty text" : view.text;
  if (view.kind === "no-memo") return "No memo";
  return `${view.kind}, first byte ${view.first_byte.toString(16).padStart(2, "0")}`;
}

// list: a <tbody> for the payments. summary: an element for the progress and the last error.
export function mountScan(doc, demo, { list, summary }, fetchImpl = fetch, clock = timers) {
  let uivk = null;
  let tip = 0;
  let next = null; // the next block to scan, for the current key
  let found = 0;
  let generation = 0; // a new key makes the work of an older pass stale
  let running = false;
  let again = false;
  let problem = ""; // the last error of the pass
  let fetching = null; // the controller of the transaction in flight
  let pending = []; // the payments with no memo yet: { txid, items: [{ td, pool, index, amount }] }

  const cell = (text, code) => {
    const td = doc.createElement("td");
    if (code) {
      const el = doc.createElement("code");
      el.textContent = text;
      td.append(el);
    } else td.textContent = text;
    return td;
  };
  const say = () => {
    summary.textContent = !uivk ? "" : next === null ? "Connect to Testnet to scan." : `Scanned to block ${(next - 1).toLocaleString("en-US")}. Payments found: ${found}.${problem && " " + problem}`;
  };

  function add(result) {
    // Each getter of a BlockScan copies its list, so read each list one time.
    const { txids, pools, indexes, amounts, addresses } = result;
    const byTxid = new Map();
    for (let i = 0; i < txids.length; i += 1) {
      const memo = cell(WAITING, false);
      const row = doc.createElement("tr");
      row.append(
        cell(String(result.height), false),
        cell(pools[i], false),
        cell(`${formatZec(BigInt(amounts[i]))} ZEC`, false),
        cell(addresses[i], true),
        cell(txids[i], true),
        memo,
      );
      list.append(row);
      found += 1;
      if (!byTxid.has(txids[i])) byTxid.set(txids[i], []);
      byTxid.get(txids[i]).push({ td: memo, pool: pools[i], index: indexes[i], amount: String(amounts[i]) });
    }
    for (const [txid, items] of byTxid) pending.push({ txid, items });
  }

  // One GetTransaction for each txid. The result goes to the cells only if the key is the same.
  async function memos(mine) {
    while (pending.length && mine === generation && !doc.hidden) {
      const { txid, items } = pending.shift();
      const controller = new AbortController();
      fetching = controller;
      const timer = clock.set(() => controller.abort(), STALL_MS);
      let texts;
      let step = "fetch";
      try {
        const withSignal = (url, options) => fetchImpl(url, { ...options, signal: controller.signal });
        const full = await transaction(protocolOrder(txid), ENDPOINT, withSignal);
        if (mine !== generation) return;
        step = "decrypt";
        if (full.chain === "mempool") texts = items.map(() => MEMPOOL);
        else if (full.chain === "fork") texts = items.map(() => FORK);
        else {
          const id = demo.tx_id(full.data); // undefined for a v6 transaction
          if (id !== undefined && id !== txid) texts = items.map(() => OTHER_TX);
          else {
            const notes = demo.decrypt_tx(full.data, uivk);
            const { pools, indexes, amounts, memos: views } = notes;
            const note = id === undefined ? UNCHECKED : "";
            texts = items.map((item) => {
              const at = pools.findIndex((pool, n) => pool === item.pool && indexes[n] === item.index);
              return at >= 0 && String(amounts[at]) === item.amount ? memoText(views[at]) + note : MISMATCH;
            });
          }
        }
      } catch (error) {
        if (mine !== generation) return;
        const text = controller.signal.aborted ? NO_ANSWER : step === "fetch" ? `No transaction from Testnet: ${error.message}` : `No memo is read: ${error.message}`;
        texts = items.map(() => text);
      } finally {
        clock.clear(timer);
      }
      items.forEach((item, n) => (item.td.textContent = texts[n]));
    }
  }

  async function pass() {
    const mine = generation;
    if (!uivk || !tip || doc.hidden) return; // a visible page sends a height, and the scan starts then
    problem = "";
    next ??= Math.max(1, tip - WINDOW + 1);
    if (next > tip) {
      await memos(mine); // a page that is visible again with the same height still has memos to read
      return mine === generation ? say() : undefined;
    }
    const controller = new AbortController();
    let timer;
    const arm = () => {
      clock.clear(timer);
      timer = clock.set(() => controller.abort(), STALL_MS);
    };
    const withSignal = (url, options) => fetchImpl(url, { ...options, signal: controller.signal });
    try {
      arm();
      for await (const block of blocks(next, tip, ENDPOINT, withSignal)) {
        if (mine !== generation || doc.hidden) break;
        arm();
        const height = next;
        next += 1;
        try {
          add(demo.scan_block(block, uivk));
        } catch (error) {
          problem = `Block ${height.toLocaleString("en-US")}: ${error.message}`;
        }
      }
    } catch (error) {
      problem = controller.signal.aborted ? "No answer from Testnet. The scan tries again with the next block height." : `Testnet scan: ${error.message}`;
    } finally {
      clock.clear(timer);
    }
    await memos(mine);
    if (mine === generation) say();
  }

  // One pass at a time. A new height or a new key during a pass makes one more pass.
  async function run() {
    if (running) {
      again = true;
      return;
    }
    running = true;
    try {
      do {
        again = false;
        await pass();
      } while (again);
    } finally {
      running = false;
    }
  }

  doc.addEventListener(TIP_EVENT, (event) => {
    tip = event.detail.height;
    run();
  });

  return {
    // A new UIVK starts again from the window. A null key stops the scan and clears the list.
    setKey(key) {
      if (key === uivk) return;
      uivk = key;
      generation += 1;
      next = null;
      found = 0;
      problem = "";
      pending = [];
      fetching?.abort();
      list.replaceChildren();
      say();
      if (key) run();
    },
  };
}
