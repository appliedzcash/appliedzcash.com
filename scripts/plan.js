// Plan page: one prompt from the text of the builder, an optional spec file, the full text of the site
// (llms-full.txt) and the instructions on the page. The prompt stays in the browser until the builder copies it.

import { setStatus } from "./values.js";

const $ = (id) => document.getElementById(id);
const app = $("app-input");
const spec = $("spec-input");
const copy = $("copy-button");
const download = $("download-button");
const result = $("plan-result");
const status = $("plan-status");
const instructions = $("plan-instructions").textContent.trim();

let site = ""; // The full text of the site.
let file = null; // The spec file: { name, text }.
let fileError = "";
let reading = null; // The chosen spec file while the script reads it. Then there is no prompt.
let prompt = ""; // The prompt for the current input, or "" if there is no input.

// A spec file must be Markdown or plain text in UTF-8. Other bytes are an error.
async function readText(chosen) {
  if (!/\.(md|markdown|txt)$/i.test(chosen.name)) {
    throw new Error(`${chosen.name} is not a Markdown or text file. Attach it in your AI assistant.`);
  }
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(await chosen.arrayBuffer()).trim();
  } catch {
    throw new Error(`${chosen.name} is not UTF-8 text.`);
  }
}

// The long text comes first and the instructions come last.
function build(description) {
  const parts = ["<site>", site, "</site>", "", "<spec>"];
  if (description) parts.push(description);
  if (file) parts.push(`<file name="${file.name}">`, file.text, "</file>");
  parts.push("</spec>", "", instructions);
  return parts.join("\n");
}

function size() {
  const tokens = Math.round(prompt.length / 4000) * 1000; // About 4 characters for each token.
  return `The prompt has ${prompt.length.toLocaleString("en")} characters (about ${tokens.toLocaleString("en")} tokens).`;
}

function update() {
  const description = app.value.trim();
  prompt = !reading && !fileError && (description || file) ? build(description) : "";
  copy.disabled = download.disabled = !prompt;
  result.textContent = prompt ? size() : "";
  if (reading) {
    status.dataset.state = "loading";
    status.textContent = "Wait";
  } else {
    setStatus(status, fileError);
  }
}

app.addEventListener("input", update);

spec.addEventListener("change", async () => {
  const chosen = spec.files[0] ?? null;
  file = null;
  fileError = "";
  reading = chosen;
  update(); // Clear the prompt of the last file at once.
  if (!chosen) return;
  let text = null;
  let error = "";
  try {
    text = await readText(chosen);
  } catch (failure) {
    error = failure.message;
  }
  if (reading !== chosen) return; // The builder chose a different file in the meantime.
  reading = null;
  if (error) fileError = error;
  else file = { name: chosen.name, text };
  update();
});

copy.addEventListener("click", async () => {
  try {
    await navigator.clipboard.writeText(prompt);
    result.textContent = `${size()} The prompt is on your clipboard. Paste it in your AI assistant.`;
  } catch (error) {
    setStatus(status, `the browser cannot copy the prompt (${error.message}). Download the prompt.`);
  }
});

download.addEventListener("click", () => {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([prompt], { type: "text/markdown" }));
  link.download = "zcash-app-plan-prompt.md";
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  result.textContent = `${size()} The prompt is in zcash-app-plan-prompt.md. Attach the file in your AI assistant.`;
});

try {
  const response = await fetch("../llms-full.txt");
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  site = (await response.text()).trim();
  app.disabled = spec.disabled = false;
  update();
} catch (error) {
  setStatus(status, `the browser cannot load the text of the site (${error.message}).`);
}
