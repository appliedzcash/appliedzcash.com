// Canonical action pairing demo. Each click builds the bundle again. The page compares the
// cmx values with the previous build of the same mode and the same inputs.

import { loadDemo } from "./wasm.js";
import { setStatus, showValues, swatch, u32 } from "./values.js";

const $ = (id) => document.getElementById(id);
const keyInput = $("pkey-input");
const ctxInput = $("ctx-input");
const spendsInput = $("spends-input");
const outputsInput = $("outputs-input");
const actionsInput = $("actions-input");
const canonicalButton = $("canonical-button");
const standardButton = $("standard-button");
const title = $("build-title");
const seedValues = $("seed-values");
const body = $("pairing-body");
const result = $("pairing-result");
const status = $("demo-status");

const randomHex = (bytes) =>
  Array.from(crypto.getRandomValues(new Uint8Array(bytes)), (b) => b.toString(16).padStart(2, "0")).join("");
const short = (hex) => `${hex.slice(0, 8)}…${hex.slice(-4)}`;

// The cmx values of the last build, for each mode and set of inputs.
const last = new Map();

function show(bundle, mode) {
  title.textContent = `Bundle: ${mode} build`;
  showValues(seedValues, [[mode === "canonical" ? "Pairing seed d" : "Random seed", bundle.seed]]);

  const { spend_labels, nullifiers, output_labels, cmxs } = bundle;
  const shownCmxs = [...body.querySelectorAll("tr")].map((row) => row.cells[4]?.querySelector("code")?.title);
  body.replaceChildren(
    ...cmxs.map((cmx, a) => {
      const row = document.createElement("tr");
      const cells = [String(a), spend_labels[a], short(nullifiers[a]), output_labels[a], short(cmx)];
      for (const [i, text] of cells.entries()) {
        const cell = document.createElement(i === 0 ? "th" : "td");
        if (i === 0) cell.scope = "row";
        if (i === 2 || i === 4) {
          const hex = i === 2 ? nullifiers[a] : cmx;
          const code = document.createElement("code");
          code.textContent = text;
          code.title = hex;
          // A cmx that changed since the last build flashes once.
          if (i === 4 && shownCmxs[a] !== undefined && shownCmxs[a] !== cmx) code.className = "changed";
          cell.append(swatch(hex), code);
        } else {
          cell.textContent = text;
        }
        if ((i === 1 && text.startsWith("dummy")) || (i === 3 && text.startsWith("dummy"))) {
          cell.className = "dummy";
        }
        row.append(cell);
      }
      return row;
    }),
  );
}

// A required number field: empty is an error here, since a button runs the build.
function count(input, name) {
  const value = u32(input.value, name);
  if (value === null) throw new Error(`${name} is empty.`);
  return value;
}

function run(demo, mode) {
  const inputs = [keyInput.value, ctxInput.value, spendsInput.value, outputsInput.value, actionsInput.value];
  try {
    const bundle = demo.pair(
      keyInput.value,
      ctxInput.value,
      count(spendsInput, "The number of spends"),
      count(outputsInput, "The number of outputs"),
      count(actionsInput, "The number of actions"),
      mode === "canonical",
      randomHex(32),
    );
    show(bundle, mode);
    const id = JSON.stringify([mode, ...inputs]);
    const cmxs = bundle.cmxs.join();
    const previous = last.get(id);
    last.set(id, cmxs);
    if (previous === undefined) {
      result.className = "result";
      result.textContent = "This is the first build with these inputs. Click the same button again.";
    } else if (previous === cmxs) {
      result.className = "result match";
      result.textContent = "The cmx values are the same as in the previous build.";
    } else {
      result.className = "result mismatch";
      result.textContent = "The cmx values are different from the previous build.";
    }
    setStatus(status);
  } catch (error) {
    body.replaceChildren();
    seedValues.replaceChildren();
    result.textContent = "";
    setStatus(status, error.message);
  }
}

try {
  const demo = await loadDemo();
  canonicalButton.addEventListener("click", () => run(demo, "canonical"));
  standardButton.addEventListener("click", () => run(demo, "standard"));
  keyInput.value = randomHex(32);
  for (const el of [keyInput, ctxInput, spendsInput, outputsInput, actionsInput, canonicalButton, standardButton]) {
    el.disabled = false;
  }
  run(demo, "canonical");
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
