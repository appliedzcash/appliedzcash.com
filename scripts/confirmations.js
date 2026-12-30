// Confirmations and expiry demo: the height, the average time and the clock time of each event of a payment.

import { BLOCK_SECONDS, duration, timeline, whole } from "./confirmations-timeline.js";
import { setStatus } from "./values.js";

const $ = (id) => document.getElementById(id);
const inputs = ["height-input", "trusted-input", "untrusted-input", "expiry-input"].map($);
const [height, trusted, untrusted, expiry] = inputs;
const cells = ["now", "mined", "change", "payment", "expiry", "differentNotes"].map((name) => [name, $(`row-${name}`)]);
const count = new Intl.NumberFormat("en-US");
const clock = new Intl.DateTimeFormat(undefined, { month: "numeric", day: "numeric", hour: "numeric", minute: "2-digit" });

function update() {
  let tip;
  let heights = {};
  try {
    tip = whole(height.value, "the last block", 1);
    const policy = {
      trusted: whole(trusted.value, "trusted notes", 1),
      untrusted: whole(untrusted.value, "untrusted notes", 1),
    };
    heights = { now: tip, ...timeline({ tip, ...policy, expires: expiry.value === "default" }) };
    setStatus($("demo-status"));
  } catch (error) {
    setStatus($("demo-status"), error.message);
  }
  const now = Date.now();
  for (const [name, row] of cells) {
    const at = heights[name];
    const blocks = at - tip;
    const texts = at === undefined ? ["", "", ""]
      : at === null ? ["None", "None", "None"]
      : [count.format(at), duration(blocks), clock.format(now + blocks * BLOCK_SECONDS * 1000)];
    row.querySelectorAll("td").forEach((td, i) => (td.textContent = texts[i]));
  }
}

for (const input of inputs) {
  input.addEventListener("input", update);
  input.disabled = false;
}
update();
