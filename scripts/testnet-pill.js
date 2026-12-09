// The Testnet control of a demo: a button, a notice and a status (role="status"), right after the head of the demo.
// A page with no demo gets none. A tool box (.demo.tool, for example the planner or the memo encoder) gets none. No request before a click. After a click, the status shows "Testnet, block N"
// and refreshes every 30 seconds while visible. Each height goes to the scan of the page (testnet-scan.js) as an event. It has its own status, apart from the one of the demo. Nothing is stored.

import { latestBlock } from "./testnet.js";
import { TIP_EVENT } from "./testnet-scan.js";

const NOTE = "The server sees your IP address and the blocks the page gets.";
const timers = { set: (fn, ms) => setInterval(fn, ms), clear: (id) => clearInterval(id) };

export function mountPill(doc, fetchImpl = fetch, clock = timers) {
  const head = doc.querySelector(".demo:not(.tool) .demo-head");
  if (!head) return null;
  const pill = doc.createElement("span");
  pill.className = "chain-pill";
  const button = doc.createElement("button");
  button.type = "button";
  button.className = "secondary";
  button.textContent = "Connect to Testnet";
  const note = doc.createElement("span");
  note.id = "chain-note";
  note.textContent = NOTE;
  const status = doc.createElement("p");
  status.className = "status"; // the look of the status of the demo
  status.id = "chain-status";
  status.setAttribute("role", "status");
  status.tabIndex = -1; // focus moves here when the button goes away
  button.setAttribute("aria-describedby", note.id);
  pill.append(button, note, status);
  let timer;
  let latest = 0;

  const say = (text) => {
    if (status.textContent !== text) status.textContent = text;
  };

  async function update() {
    const mine = ++latest;
    if (status.dataset.state === "ready") status.setAttribute("aria-live", "off");
    try {
      const controller = new AbortController();
      const timeout = setTimeout(() => controller.abort(), 20000);
      const { height } = await latestBlock(undefined, (url, options) =>
        fetchImpl(url, { ...options, signal: controller.signal })
      ).finally(() => clearTimeout(timeout));
      if (mine !== latest) return;
      const first = status.dataset.state !== "ready";
      status.dataset.state = "ready";
      say(`Testnet, block ${height.toLocaleString("en-US")}`);
      doc.dispatchEvent(new CustomEvent(TIP_EVENT, { detail: { height } })); // the scan of the page starts here
      if (first) {
        if (doc.activeElement === button) status.focus();
        button.hidden = true;
        note.hidden = true;
      }
    } catch {
      if (mine !== latest) return;
      clock.clear(timer);
      status.dataset.state = "error";
      status.removeAttribute("aria-live");
      button.removeAttribute("aria-disabled");
      button.hidden = false;
      note.hidden = false;
      say("Testnet, no connection. The demos work offline.");
    }
  }

  const poll = () => {
    clock.clear(timer);
    timer = clock.set(() => doc.hidden || update(), 30000);
  };
  button.addEventListener("click", () => {
    if (status.dataset.state === "loading") return;
    status.dataset.state = "loading";
    button.setAttribute("aria-disabled", "true");
    say("Connecting to Testnet");
    poll();
    update();
  });
  // A hidden page stops the refresh. A visible page refreshes once, then goes on.
  doc.addEventListener("visibilitychange", () => {
    if (status.dataset.state !== "ready") return;
    if (doc.hidden) clock.clear(timer);
    else {
      poll();
      update();
    }
  });
  head.after(pill);
  return pill;
}
