// Batch payouts demo: the demo crate's batch_payment_link writes a ZIP 321 URI for many payments.

import { loadDemo } from "./wasm.js";
import { setStatus, showValues } from "./values.js";

const $ = (id) => document.getElementById(id);
const rowsContainer = $("rows");
const addButton = $("add-row");
const values = $("batch-values");
const qr = $("batch-qr");
const status = $("demo-status");

// The Rust side validates each amount first, so these helpers see valid decimals only.
const toZatoshis = (amount) => {
  const [whole, fraction = ""] = amount.trim().split(".");
  return BigInt(whole) * 100000000n + BigInt(fraction.padEnd(8, "0"));
};
const formatZec = (zatoshis) => {
  const fraction = (zatoshis % 100000000n).toString().padStart(8, "0").replace(/0+$/, "");
  return `${zatoshis / 100000000n}${fraction ? "." + fraction : ""}`;
};

let rowCount = 0;

function makeRow(address = "", amount = "", memo = "") {
  const n = ++rowCount;
  const row = document.createElement("div");
  row.className = "batch-row";
  row.innerHTML = `
    <label for="row-${n}-address">Address</label>
    <textarea id="row-${n}-address" class="row-address" rows="2" spellcheck="false"></textarea>
    <div class="field-row">
      <div>
        <label for="row-${n}-amount">Amount in ZEC</label>
        <input id="row-${n}-amount" class="row-amount" type="text" inputmode="decimal" autocomplete="off" />
      </div>
      <div>
        <label for="row-${n}-memo">Memo</label>
        <input id="row-${n}-memo" class="row-memo" type="text" autocomplete="off" spellcheck="false" />
      </div>
    </div>
    <div class="actions">
      <button type="button" class="row-remove secondary">Remove row</button>
    </div>
  `;
  row.querySelector(".row-address").value = address;
  row.querySelector(".row-amount").value = amount;
  row.querySelector(".row-memo").value = memo;
  return row;
}

try {
  const demo = await loadDemo();

  const collect = () => {
    const addresses = [];
    const amounts = [];
    const memos = [];
    for (const row of rowsContainer.querySelectorAll(".batch-row")) {
      addresses.push(row.querySelector(".row-address").value);
      amounts.push(row.querySelector(".row-amount").value);
      memos.push(row.querySelector(".row-memo").value);
    }
    return { addresses, amounts, memos };
  };

  const update = () => {
    const { addresses, amounts, memos } = collect();
    try {
      const link = demo.batch_payment_link(addresses, amounts, memos);
      const rows = [
        ["Payments", String(addresses.length)],
        ["Total", `${formatZec(amounts.reduce((sum, a) => sum + toZatoshis(a), 0n))} ZEC`],
        ["ZIP 321 URI", link.uri],
      ];
      showValues(values, rows);
      qr.innerHTML = link.qr_svg;
      setStatus(status);
    } catch (error) {
      values.replaceChildren();
      qr.replaceChildren();
      setStatus(status, error.message);
    }
  };

  const wireRow = (row) => {
    row.querySelectorAll("input, textarea").forEach((el) => el.addEventListener("input", update));
    row.querySelector(".row-remove").addEventListener("click", () => {
      if (rowsContainer.querySelectorAll(".batch-row").length > 1) {
        row.remove();
        update();
      }
    });
  };

  const addRow = (address = "", amount = "", memo = "") => {
    const row = makeRow(address, amount, memo);
    wireRow(row);
    rowsContainer.appendChild(row);
  };

  // Seed with three sample Testnet rows.
  const sample = demo.customer_addresses(0, 3).addresses;
  addRow(sample[0], "0.1", "Payment 1");
  addRow(sample[1], "0.25", "Payment 2");
  addRow(sample[2], "0.5", "Payment 3");

  addButton.addEventListener("click", () => {
    addRow();
    update();
  });
  addButton.disabled = false;
  update();
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
