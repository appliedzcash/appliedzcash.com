// Offline signing demo: read a PCZT in the browser. The bytes stay on the device: the demo
// has no storage and no network call. Each row has the roles that ZIP 374 names for its field.

import { loadDemo } from "./wasm.js";
import { setStatus, showValues } from "./values.js";

const $ = (id) => document.getElementById(id);
const select = $("example-select");
const fileInput = $("file-input");
const hexInput = $("hex-input");
const hexButton = $("hex-button");
const changedOnly = $("changed-only");
const summary = $("pczt-values");
const body = $("pczt-body");
const status = $("demo-status");

const STAGES = ["Creator and Constructor", "IO Finalizer", "Updater", "Prover", "Signer"];
const MAX_BYTES = 1 << 20;

// "orchard-2-io-finalizer" gives the pool and the stage number.
const stageOf = (name) => {
  const [pool, stage] = name.split("-");
  return { pool, stage: Number(stage) };
};
const exampleLabel = (name) => {
  const { pool, stage } = stageOf(name);
  return `${pool[0].toUpperCase()}${pool.slice(1)}, stage ${stage}: ${STAGES[stage - 1]}`;
};

// The bytes of a hexadecimal text, with spaces and an optional 0x prefix allowed.
function parseHex(text) {
  const hex = text.replace(/\s+/g, "").replace(/^0x/i, "");
  if (hex === "") throw new Error("The text is empty. Paste the bytes of a PCZT in hexadecimal.");
  if (hex.length % 2 !== 0 || !/^[0-9a-f]+$/i.test(hex)) {
    throw new Error("The text is not hexadecimal bytes. Use the digits 0 to 9 and the letters a to f.");
  }
  // The reader also checks the size. This check stops a large text before it becomes bytes.
  if (hex.length > 2 * MAX_BYTES) throw new Error("The PCZT bytes are too large. The demo reads up to 1 MiB.");
  return Uint8Array.from(hex.match(/../g), (pair) => parseInt(pair, 16));
}

const cell = (row, text, code) => {
  const td = row.insertCell();
  if (code) {
    const el = document.createElement("code");
    el.textContent = text;
    td.append(el);
  } else {
    td.textContent = text;
  }
  return td;
};

// The rows of a reading as [name, state, value, sets, clears, reads] lists. Each getter copies its
// array, so the function reads each array one time.
const rowsOf = (r) => {
  const [states, values, sets, clears, reads] = [r.states, r.values, r.sets, r.clears, r.reads];
  return r.names.map((name, i) => [name, states[i], values[i], sets[i], clears[i], reads[i]]);
};

let current = null; // { reading, previous }

function render() {
  const { reading, previous } = current;
  const before = new Map((previous ? rowsOf(previous) : []).map((row) => [row[0], `${row[1]}|${row[2]}`]));
  const rows = rowsOf(reading).map((row) => ({ row, changed: previous && before.get(row[0]) !== `${row[1]}|${row[2]}` }));
  changedOnly.disabled = !previous;
  if (!previous) changedOnly.checked = false;
  const shown = changedOnly.checked && previous ? rows.filter((item) => item.changed) : rows;
  body.replaceChildren();
  for (const { row, changed } of shown) {
    const [name, state, value, sets, clears, reads] = row;
    const tr = body.insertRow();
    cell(tr, changed ? `${name} (changed)` : name, true);
    cell(tr, state === "absent" ? "absent" : value === "" ? "(empty)" : value, state !== "absent");
    cell(tr, sets);
    cell(tr, clears);
    cell(tr, reads);
  }
  showValues(summary, [
    ["encoding version", String(reading.encoding_version)],
    ["rows", `${rows.length} (${rows.filter((item) => item.row[1] === "present").length} present)`],
    ["ZIP 374 text", reading.zip_374_commit.slice(0, 7)],
  ]);
}

try {
  const demo = await loadDemo();
  const examples = demo.pczt_examples();
  const files = [];
  let start = 0;
  for (const length of examples.lengths) {
    files.push(examples.bytes.slice(start, start + length));
    start += length;
  }
  select.replaceChildren(
    new Option("Choose an example", ""),
    ...examples.names.map((name, i) => new Option(exampleLabel(name), String(i))),
  );

  // Shows a reading, or the error. `getBytes` gives the bytes, or a promise of them. `index` is the
  // example file, if any. A newer request replaces an older one that has not completed.
  let request = 0;
  const show = async (getBytes, index) => {
    const id = ++request;
    try {
      const bytes = await getBytes();
      if (id !== request) return;
      const reading = demo.read_pczt(bytes);
      // The previous stage is the file before it, if that file has the same pool and the stage before.
      const here = index === null ? null : stageOf(examples.names[index]);
      const before = here && here.stage > 1 ? stageOf(examples.names[index - 1]) : null;
      const same = before && before.pool === here.pool && before.stage === here.stage - 1;
      current = { reading, previous: same ? demo.read_pczt(files[index - 1]) : null };
      render();
      setStatus(status);
    } catch (error) {
      if (id !== request) return;
      current = null;
      body.replaceChildren();
      summary.replaceChildren();
      changedOnly.disabled = true;
      changedOnly.checked = false;
      setStatus(status, error.message ?? String(error));
    }
  };

  select.addEventListener("change", () => {
    const index = Number(select.value);
    if (select.value !== "") show(() => files[index], index);
  });
  fileInput.addEventListener("change", () => {
    const file = fileInput.files[0];
    if (!file) return;
    select.value = "";
    fileInput.value = ""; // The same file can be chosen again.
    show(async () => new Uint8Array(await file.slice(0, MAX_BYTES + 1).arrayBuffer()), null);
  });
  hexButton.addEventListener("click", () => {
    select.value = "";
    show(() => parseHex(hexInput.value), null);
  });
  changedOnly.addEventListener("change", () => current && render());

  for (const el of [select, fileInput, hexInput, hexButton]) el.disabled = false;
  select.value = "0";
  show(() => files[0], 0);
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
