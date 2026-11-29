// Batch payouts demo: the demo crate's batch_payment_link writes a ZIP 321 URI for many payments.

import { loadDemo } from "./wasm.js";
import { setStatus, showValues } from "./values.js";

const $ = (id) => document.getElementById(id);
const rowsContainer = $("rows");
const addButton = $("add-row");
const values = $("batch-values");
const qr = $("batch-qr");
const status = $("demo-status");

function makeRow(address = "", amount = "", memo = "") {
  const row = document.createElement("div");
  row.className = "batch-row";
  row.innerHTML = `
    <label>Address</label>
    <textarea class="row-address" rows="2" spellcheck="false"></textarea>
    <div class="field-row">
      <div>
        <label>Amount in ZEC</label>
        <input class="row-amount" type="text" inputmode="decimal" autocomplete="off" />
      </div>
      <div>
        <label>Memo</label>
        <input class="row-memo" type="text" autocomplete="off" spellcheck="false" />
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
