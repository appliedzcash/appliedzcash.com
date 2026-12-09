// The scan of a demo: the payments to one UIVK in the last 40 blocks of Testnet, then in each new block.
// It starts when the Testnet control (testnet-pill.js) has a block height, so there is no request before a click.
// The control has the connection and the page visibility. It sends "testnet-tip" with each height that it gets.
// A hidden page stops the scan after the block in work. A visible page makes the control send a height, and the scan
// goes on from the next block. Each block is one call of scan_block. The scan runs on the main thread. Nothing is stored.

import { ENDPOINT, blocks } from "./testnet.js";
import { formatZec } from "./values.js";

export const WINDOW = 40;
export const TIP_EVENT = "testnet-tip";
const STALL_MS = 30000; // a stream with no block for this long is cut, in line with the poll of the control
const timers = { set: (fn, ms) => setTimeout(fn, ms), clear: (id) => clearTimeout(id) };

const COLUMNS = ["Block", "Pool", "Amount", "Address", "Transaction"];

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
    const { txids, pools, amounts, addresses } = result;
    for (let i = 0; i < txids.length; i += 1) {
      const row = doc.createElement("tr");
      row.append(
        cell(String(result.height), false),
        cell(pools[i], false),
        cell(`${formatZec(BigInt(amounts[i]))} ZEC`, false),
        cell(addresses[i], true),
        cell(txids[i], true),
      );
      list.append(row);
      found += 1;
    }
  }

  async function pass() {
    const mine = generation;
    if (!uivk || !tip || doc.hidden) return; // a visible page sends a height, and the scan starts then
    problem = "";
    next ??= Math.max(1, tip - WINDOW + 1);
    if (next > tip) return say();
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
      list.replaceChildren();
      say();
      if (key) run();
    },
  };
}
