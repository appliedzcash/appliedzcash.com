// Address per customer demo: addresses of the demo shop key, and the index of a pasted address.
// The scan lists the Testnet payments to the shop key and the index of each receiving address.

import { loadDemo } from "./wasm.js";
import { mountScan } from "./testnet-scan.js";
import { setStatus, showValues, u32 } from "./values.js";

const $ = (id) => document.getElementById(id);
const start = $("start-input");
const count = $("count-input");
const values = $("address-values");
const find = $("find-input");
const result = $("find-result");
const status = $("demo-status");

const SHOP_SEED = "07".repeat(32);

try {
  const demo = await loadDemo();
  const list = () => {
    try {
      const first = u32(start.value, "The start index");
      const n = u32(count.value, "The count");
      if (first === null || n === null) return; // An empty field: wait for input.
      const addresses = demo.customer_addresses(first, n);
      showValues(
        values,
        Array.from(addresses.indexes, (j, i) => [`Customer j = ${j}`, addresses.addresses[i]]),
      );
      setStatus(status);
      return addresses;
    } catch (error) {
      values.replaceChildren();
      setStatus(status, error.message);
    }
  };
  const lookup = () => {
    result.className = "result";
    if (!find.value.trim()) {
      result.textContent = "";
      return;
    }
    try {
      const j = demo.find_customer(find.value);
      if (j === undefined) {
        result.textContent = "This address is from a different key.";
        result.classList.add("mismatch");
      } else {
        result.textContent = `This address is from the shop key. It is the address of customer j = ${j}.`;
        result.classList.add("match");
      }
    } catch (error) {
      result.textContent = error.message;
      result.classList.add("mismatch");
    }
  };

  start.addEventListener("input", list);
  count.addEventListener("input", list);
  find.addEventListener("input", lookup);
  for (const el of [start, count, find]) el.disabled = false;
  const first = list();
  find.value = first.addresses[first.addresses.length - 1];
  lookup();
  // The scan lists the payments to the demo shop key, with the index j of each receiving address.
  const customer = (address) => {
    const j = demo.find_customer(address);
    return j === undefined ? "Other key" : `j = ${j}`;
  };
  const scan = mountScan(document, demo, { list: $("scan-payments"), summary: $("scan-summary"), label: customer });
  scan.setKey(demo.viewing_keys(SHOP_SEED).uivk);
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
