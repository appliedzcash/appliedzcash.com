// The actions of recent Testnet blocks, for the polite actions calculator: the last 40 blocks, then each new block.
// block_actions of the demo crate counts the Orchard and Ironwood actions of a compact block. It needs no key.
// The control (testnet-pill.js) sends each height, so there is no request before a click. Nothing is stored.
// The loop follows the loop of testnet-scan.js: the same window, the stop on a hidden page and the cut of a stalled
// stream. testnet-scan.js finds the payments to one key. This file only counts actions, so it has its own loop.

import { ENDPOINT, blocks } from "./testnet.js";
import { TIP_EVENT, WINDOW } from "./testnet-scan.js";

// ZIP 218: the Orchard and Ironwood actions of all transactions in one block.
export const BLOCK_LIMIT = 330;
// Bytes of each Orchard-protocol action in a compact block: nullifier, cmx,
// ephemeral key and the 52-byte ciphertext prefix.
export const COMPACT_ACTION_BYTES = 148;
const STALL_MS = 30000;
const timers = { set: (fn, ms) => setTimeout(fn, ms), clear: (id) => clearTimeout(id) };

const count = new Intl.NumberFormat("en-US");
const decimal = new Intl.NumberFormat("en-US", { maximumSignificantDigits: 3 });
const share = new Intl.NumberFormat("en-US", { maximumFractionDigits: 1 });
const message = (error) => (error instanceof Error ? error.message : String(error));

export function bytes(n) {
  const units = ["bytes", "kB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1000 && i < units.length - 1) {
    n /= 1000;
    i += 1;
  }
  return `${i === 0 ? count.format(n) : decimal.format(n)} ${units[i]}`;
}

// list: a <tbody> for one row per block. summary: an element for the totals and the last error.
export function mountBlocks(doc, demo, { list, summary }, fetchImpl = fetch, clock = timers) {
  let tip = 0;
  let next = null; // the next block to count
  const rows = new Map(); // height -> { total, row }
  let running = false;
  let again = false;
  let problem = ""; // the last error of the pass

  const say = () => {
    const heights = [...rows.keys()];
    let text = "";
    if (heights.length) {
      const total = [...rows.values()].reduce((sum, r) => sum + r.total, 0);
      const [first, last] = [Math.min(...heights), Math.max(...heights)].map((h) => count.format(h));
      text = `Blocks ${first} to ${last} have ${count.format(total)} actions. The mean is ${share.format(total / heights.length)} actions in each block. A light wallet downloads ${bytes(total * COMPACT_ACTION_BYTES)} for these actions.`;
    }
    summary.textContent = [text, problem].filter(Boolean).join(" ");
  };

  function add(scan) {
    const { height, orchard_actions: orchard, ironwood_actions: ironwood } = scan;
    const total = orchard + ironwood;
    const row = doc.createElement("tr");
    const head = doc.createElement("th");
    head.scope = "row";
    head.textContent = count.format(height);
    row.append(head);
    for (const text of [count.format(orchard), count.format(ironwood), count.format(total), `${share.format((total / BLOCK_LIMIT) * 100)}%`]) {
      const cell = doc.createElement("td");
      cell.textContent = text;
      row.append(cell);
    }
    list.append(row);
    rows.set(height, { total, row });
  }

  async function pass() {
    if (!tip || doc.hidden) return; // a visible page sends a height, and the count starts then
    problem = "";
    if (next !== null && tip < next - 1) {
      // A lower height: a reorg, or a server that is behind. The window starts again from this height.
      rows.clear();
      list.replaceChildren();
      next = null;
    }
    next ??= Math.max(1, tip - WINDOW + 1);
    next = Math.max(next, tip - WINDOW + 1); // after a hidden page, the window skips the blocks before the last 40
    for (const [height, { row }] of rows) {
      if (height <= tip - WINDOW) {
        row.remove();
        rows.delete(height);
      }
    }
    if (next > tip) return say();
    const controller = new AbortController();
    let timer;
    const arm = () => {
      clock.clear(timer);
      timer = clock.set(() => controller.abort(), STALL_MS);
    };
    const withSignal = (url, options) => fetchImpl(url, { ...options, signal: controller.signal });
    const [start, end] = [next, tip];
    try {
      arm();
      for await (const block of blocks(start, end, ENDPOINT, withSignal)) {
        if (doc.hidden) break;
        arm();
        const height = next;
        next += 1;
        try {
          const scan = demo.block_actions(block);
          const sent = count.format(scan.height);
          if (scan.height < start || scan.height > end) problem = `The server sent block ${sent}, out of the range ${count.format(start)} to ${count.format(end)}. The demo skips it.`;
          else if (rows.has(scan.height)) problem = `The server sent block ${sent} two times. The demo counts it one time.`;
          else add(scan);
        } catch (error) {
          problem = `Block ${count.format(height)}: ${message(error)}`;
        }
      }
    } catch (error) {
      problem = controller.signal.aborted ? "No answer from Testnet. The demo tries again with the next block height." : `Testnet: ${message(error)}`;
    } finally {
      clock.clear(timer);
    }
    say();
  }

  // One pass at a time. A new height during a pass makes one more pass.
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
}
