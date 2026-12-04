// Plan page: two prompts for the AI assistant of a builder. The text stays in the browser until the builder copies
// a prompt.
// Step 1, plan: the short pages (llms-brief.txt), the text and the spec file of the builder, and the plan instructions.
// Step 2, check: the full text of each page with a link in the plan (llms-full.txt), the spec, the links with no
// page, the plan and the check instructions.

import { setStatus } from "./values.js";

const SITE = "https://appliedzcash.com/";
// tools/site_index.py starts each page of llms-brief.txt and llms-full.txt with this text.
const PAGE_START = `\n---\n\nPage: ${SITE}`;
// A link to the site in a plan: the host as a full word (also with "https://"), then the text up to a space, a
// quote or a bracket. "notappliedzcash.com", "appliedzcash.community" and "appliedzcash.com.example" are no links.
const LINK = /(?<![\w.-])(?:https?:\/\/)?appliedzcash\.com(?![\w-]|\.[\w-])(?:\/[^\s"'<>()[\]]*)?/gi;

const $ = (id) => document.getElementById(id);
const app = $("app-input");
const spec = $("spec-input");
const planInput = $("plan-input");
const planInstructions = $("plan-instructions").textContent.trim();
const checkInstructions = $("check-instructions").textContent.trim();

let brief = ""; // The short pages of the site.
const pages = new Map(); // The full text of each page, by path, for example "patterns/bound-notes/".
let file = null; // The spec file: { name, text }.
let fileError = "";
let reading = null; // The chosen spec file while the script reads it. Then there is no prompt.

// One box for each step: the prompt, its buttons, its result line and its status pill.
const boxes = {};
for (const step of ["plan", "check"]) {
  const box = {
    prompt: "",
    info: "",
    file: `zcash-app-${step}-prompt.md`,
    copy: $(`${step}-copy`),
    download: $(`${step}-download`),
    result: $(`${step}-result`),
    status: $(`${step}-status`),
  };
  box.copy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(box.prompt);
      box.result.textContent = `${box.info} The prompt is on your clipboard. Paste it in your AI assistant.`;
    } catch (error) {
      setStatus(box.status, `the browser cannot copy the prompt (${error.message}). Download the prompt.`);
    }
  });
  box.download.addEventListener("click", () => {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([box.prompt], { type: "text/markdown" }));
    link.download = box.file;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    box.result.textContent = `${box.info} The prompt is in ${box.file}. Attach the file in your AI assistant.`;
  });
  boxes[step] = box;
}

function size(prompt) {
  const tokens = Math.round(prompt.length / 4000) * 1000; // About 4 characters for each token.
  return `The prompt has ${prompt.length.toLocaleString("en")} characters (about ${tokens.toLocaleString("en")} tokens).`;
}

// Shows the prompt of a box, or its state: "wait" while the script reads a file, or an error.
function show(box, prompt, { note = "", error = "", wait = false } = {}) {
  box.prompt = prompt;
  box.info = prompt ? [note, size(prompt)].filter(Boolean).join(" ") : "";
  box.copy.disabled = box.download.disabled = !prompt;
  box.result.textContent = box.info;
  if (wait) {
    box.status.dataset.state = "loading";
    box.status.textContent = "Wait";
  } else {
    setStatus(box.status, error);
  }
}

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

// The text and the spec file of the builder, or "" if there is neither.
function specBlock() {
  const description = app.value.trim();
  if (!description && !file) return "";
  const parts = ["<spec>"];
  if (description) parts.push(description);
  if (file) parts.push(`<file name="${file.name}">`, file.text, "</file>");
  parts.push("</spec>");
  return parts.join("\n");
}

// The links to the site in a plan, in order, with no repeats. A cited link has the exact host and the exact path of
// a page, with or without the last "/". The script keeps the path of a cited link, and the full URL of each other link.
function links(plan) {
  const cited = new Set();
  const unknown = new Set();
  for (const [text] of plan.matchAll(LINK)) {
    const link = text.replace(/[.,;:!?]+$/, ""); // A punctuation mark after a link ends the sentence.
    const url = new URL(/^https?:\/\//i.test(link) ? link : `https://${link}`);
    const path = url.pathname.slice(1).replace(/([^/])$/, "$1/");
    if (url.hostname === "appliedzcash.com" && pages.has(path)) cited.add(path);
    else unknown.add(`${url.origin}${url.pathname}`);
  }
  return { cited: [...cited], unknown: [...unknown] };
}

// In each prompt, the long text comes first and the instructions come last.
function planPrompt(specText) {
  return ["<site>", brief, "</site>", "", specText, "", planInstructions].join("\n");
}

function checkPrompt(plan, cited, unknown, specText) {
  const parts = ["<pages>", cited.map((path) => `Page: ${SITE}${path}\n\n${pages.get(path)}`).join("\n\n---\n\n"), "</pages>", ""];
  if (specText) parts.push(specText, "");
  if (unknown.length) parts.push("<unknown>", ...unknown, "</unknown>", "");
  parts.push("<plan>", plan, "</plan>", "", checkInstructions);
  return parts.join("\n");
}

function update() {
  if (reading || fileError) {
    for (const box of Object.values(boxes)) show(box, "", { error: fileError, wait: Boolean(reading) });
    return;
  }
  const specText = specBlock();
  show(boxes.plan, specText ? planPrompt(specText) : "");

  const plan = planInput.value.trim();
  if (!plan) {
    show(boxes.check, "");
    return;
  }
  const { cited, unknown } = links(plan);
  if (!cited.length) {
    show(boxes.check, "", { error: "the plan has no link to a page of appliedzcash.com. Ask your AI assistant for the URL of each page." });
    return;
  }
  let note = `The plan has links to ${cited.length} ${cited.length === 1 ? "page" : "pages"} of the site.`;
  if (unknown.length) note += ` These links are not pages of the site: ${unknown.join(", ")}.`;
  show(boxes.check, checkPrompt(plan, cited, unknown, specText), { note });
}

app.addEventListener("input", update);
planInput.addEventListener("input", update);

spec.addEventListener("change", async () => {
  const chosen = spec.files[0] ?? null;
  file = null;
  fileError = "";
  reading = chosen;
  update(); // Clear the prompts of the last file at once.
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

async function load(name) {
  const response = await fetch(`../${name}`);
  if (!response.ok) throw new Error(`${name}: HTTP ${response.status}`);
  return (await response.text()).trim();
}

try {
  const [briefText, fullText] = await Promise.all([load("llms-brief.txt"), load("llms-full.txt")]);
  brief = briefText;
  for (const chunk of fullText.split(PAGE_START).slice(1)) {
    const end = chunk.indexOf("\n");
    pages.set(chunk.slice(0, end), chunk.slice(end).trim());
  }
  if (!pages.size) throw new Error("llms-full.txt has no pages");
  app.disabled = spec.disabled = planInput.disabled = false;
  update();
} catch (error) {
  for (const box of Object.values(boxes)) setStatus(box.status, `the browser cannot load the text of the site (${error.message}).`);
}
