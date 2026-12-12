// Transaction IDs demo: the digests of a v5 transaction (ZIP 244) or a v6 transaction (ZIP 229). The
// builder changes one byte of a field, and the demo shows which digests get a new value.
import { loadDemo } from "./wasm.js";
import { setStatus, showValues } from "./values.js";

const $ = (id) => document.getElementById(id);
const txInput = $("tx-input");
const parts = $("tx-parts");
const fieldSelect = $("field-select");
const changeButton = $("change-button");
const sampleButton = $("sample-button");
const txidValues = $("txid-values");
const authValues = $("auth-values");
const result = $("change-result");
const status = $("demo-status");

const list = (names) => (names.length > 1 ? `${names.slice(0, -1).join(", ")} and ${names.at(-1)}` : names[0]);

try {
  const demo = await loadDemo();
  let offsets = new Map(); // field name -> position of one byte of the field
  let shown = new Map(); // digest name -> hex, from the last calculation

  // Calculates the digests of the transaction in the box. Returns the digests before and after.
  const calculate = () => {
    const d = demo.tx_digests(txInput.value);
    const rows = d.names.map((name, i) => [name, d.values[i]]);
    parts.textContent = `The transaction has ${d.parts}`;
    // The digests up to the txid are the txid tree. The other digests are the authorizing data tree.
    const txidRows = d.names.indexOf("txid") + 1;
    showValues(txidValues, [...rows.slice(0, txidRows), ["txid as explorers show it", d.explorer_txid]]);
    showValues(authValues, rows.slice(txidRows));

    const selected = fieldSelect.value;
    offsets = new Map(d.fields.map((name, i) => [name, d.offsets[i]]));
    fieldSelect.replaceChildren(...d.fields.map((name) => new Option(name, name)));
    if (offsets.has(selected)) fieldSelect.value = selected;
    fieldSelect.disabled = changeButton.disabled = d.fields.length === 0;

    const before = shown;
    shown = new Map(rows);
    return [before, shown];
  };

  const update = () => {
    result.textContent = "";
    try {
      calculate();
      setStatus(status);
    } catch (error) {
      for (const el of [txidValues, authValues]) el.replaceChildren();
      parts.textContent = "";
      fieldSelect.replaceChildren();
      fieldSelect.disabled = changeButton.disabled = true;
      shown = new Map();
      setStatus(status, error.message);
    }
  };

  changeButton.addEventListener("click", () => {
    const field = fieldSelect.value;
    const at = offsets.get(field) * 2;
    const hex = txInput.value.replace(/\s+/g, "").toLowerCase();
    const byte = (parseInt(hex.slice(at, at + 2), 16) ^ 1).toString(16).padStart(2, "0");
    txInput.value = hex.slice(0, at) + byte + hex.slice(at + 2);
    try {
      const [before, after] = calculate();
      setStatus(status);
      const changed = [...after.keys()].filter((name) => before.get(name) !== after.get(name));
      const txid = changed.includes("txid")
        ? "The txid is different. Thus, this field is effecting data."
        : "The txid is the same. Thus, this field is authorizing data.";
      result.textContent = `The demo changed one byte of "${field}". Digests with a new value: ${list(changed)}. ${txid}`;
    } catch (error) {
      setStatus(status, error.message);
    }
  });
  sampleButton.addEventListener("click", () => {
    txInput.value = demo.txid_sample();
    update();
  });
  txInput.addEventListener("input", update);

  txInput.value = demo.txid_sample();
  txInput.disabled = sampleButton.disabled = false;
  update();
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
