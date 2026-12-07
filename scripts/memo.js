// Concepts demo: encode a memo (ZIP 302). Type text or bytes in hex, and see the 512 bytes,
// the padding, the kind of the memo and the text that a reader gets back.

import { loadDemo } from "./wasm.js";
import { memoMeter, setStatus, showValues } from "./values.js";

const $ = (id) => document.getElementById(id);
const input = $("memo-input");
const values = $("memo-values");
const status = $("memo-status");
const result = $("memo-result");
const bytesBox = $("memo-bytes");
const dump = $("memo-dump");
const modes = document.querySelectorAll('input[name="memo-mode"]');
const examples = document.querySelectorAll("[data-memo-example]");

const SIZE = 512;
const ROW = 16; // bytes in each row of the dump

// Each example is a mode and an input.
const EXAMPLES = {
  multibyte: ["text", "Café ☕ 日本 😀"],
  511: ["text", `${"é".repeat(255)}a`],
  512: ["text", "é".repeat(256)],
  513: ["text", `a${"é".repeat(256)}`],
  nul: ["text", "Hello\u0000"],
  "no-memo": ["hex", "f6"],
  arbitrary: ["hex", "ff 00 01 02 03 04 05 06 07"],
  f5: ["hex", "f5 00 01 02 03"],
  reserved: ["hex", "f6 01"],
  zeros: ["hex", "00"],
  invalid: ["hex", "c3 28"],
};

const hexByte = (byte) => byte.toString(16).padStart(2, "0");

const KINDS = {
  text: "Text. A reader strips the trailing zero bytes and decodes the rest as UTF-8.",
  "invalid-text": "Text, from the first byte. A reader strips the trailing zero bytes and decodes the rest as UTF-8.",
  "no-memo": "No memo: 0xF6 and 511 zero bytes.",
  arbitrary: "Arbitrary data. The other 511 bytes can have any value.",
  "arbitrary-f5": "Arbitrary data. Apps used this value by private agreement in the past. New apps should use 0xFF.",
  reserved: "Reserved for a future version of ZIP 302.",
};

const el = (tag, className, text) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
};

// Control characters are invisible. The demo shows them as Unicode control pictures, for example ␀ for U+0000.
const visible = (text) =>
  text.replace(/[\u0000-\u0008\u000b-\u001f\u007f]/g, (c) =>
    String.fromCharCode(c === "\u007f" ? 0x2421 : 0x2400 + c.charCodeAt(0)),
  );

const code = (text) => el("code", "", text);
const prose = (text) => el("span", "", text);

const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;

// The bytes in rows of 16, with an offset. The first byte is in color, and the padding is gray.
// After the first row of padding only, the rows of zero bytes collapse to one line, up to the last row.
const showDump = (hex, used) => {
  const rows = SIZE / ROW;
  const lastUsed = Math.floor((used - 1) / ROW);
  const shown = new Set([...Array(Math.min(lastUsed + 2, rows)).keys(), rows - 1]);
  const lines = [];
  for (let row = 0; row < rows; row += 1) {
    if (!shown.has(row)) {
      if (shown.has(row - 1)) {
        const hidden = rows - 1 - row;
        lines.push(el("div", "gap", `⋮ ${plural(hidden, "more row")} of zero bytes (${hidden * ROW} bytes)`));
      }
      continue;
    }
    const line = el("div");
    line.append(el("span", "offset", (row * ROW).toString(16).padStart(4, "0")));
    for (let i = row * ROW; i < (row + 1) * ROW; i += 1) {
      const byte = el("span", i === 0 ? "lead" : i >= used ? "pad" : "", hex.slice(2 * i, 2 * i + 2));
      line.append(i % 8 === 0 ? "  " : " ", byte);
    }
    lines.push(line);
  }
  dump.replaceChildren(...lines);
};

// The bytes before the padding. For empty text, the demo makes no memo: the byte 0xF6 is used.
const used = (memo) => Math.max(memo.length, memo.kind === "no-memo" ? 1 : 0);

// The sentence in the result card, and its class: match, mismatch or neutral.
const verdict = (memo, mode, typed) => {
  if (memo.rejected) {
    return [
      "mismatch",
      `The memo is ${memo.length} bytes. The limit is ${SIZE} bytes. Thus, the demo rejects the memo.`,
    ];
  }
  switch (memo.kind) {
    case "text":
      if (mode === "hex") {
        if (!memo.text) return ["neutral", "The memo is empty text. No memo has a different first byte: 0xF6."];
        if (memo.trailing_zeros === 1) return ["neutral", "The memo is valid UTF-8 text. The last byte of the input is zero. A reader strips it with the padding."];
        if (memo.trailing_zeros > 1) return ["neutral", `The memo is valid UTF-8 text. The last ${memo.trailing_zeros} bytes of the input are zero. A reader strips them with the padding.`];
        return ["match", "The memo is valid UTF-8 text."];
      }
      if (memo.text === typed) return ["match", "The memo is valid UTF-8 text. A reader gets the same text back."];
      return [
        "mismatch",
        `The text ends with ${plural(memo.trailing_zeros, "zero byte")} (U+0000). A reader strips the trailing zero bytes. Thus, the reader gets different text.`,
      ];
    case "invalid-text":
      return ["mismatch", "The bytes are invalid UTF-8. Thus, a reader shows an error."];
    case "no-memo":
      return ["neutral", mode === "text" ? "For empty text, the demo makes no memo: 0xF6 and 511 zero bytes." : "A reader finds no memo."];
    case "reserved":
      return ["neutral", "The first byte is reserved. Thus, a reader of today decodes no text from the memo."];
    default:
      return ["neutral", "The memo is binary data. Thus, a reader decodes no text from it."];
  }
};

const rows = (memo, mode) => {
  const list =
    mode === "text"
      ? [
          ["Characters", code(String(memo.chars))],
          ["UTF-8 bytes", memoMeter(memo.length)],
        ]
      : [["Bytes", memoMeter(memo.length)]];
  if (memo.rejected) {
    const dropped = memo.length - memo.cut_bytes;
    list.push([
      "Cut",
      prose(mode === "text"
        ? `A wallet that cuts the text at the last character boundary keeps ${memo.cut_bytes} bytes (${plural(memo.cut_chars, "character")}). It drops ${plural(dropped, "byte")}.`
        : `A wallet that cuts the bytes keeps ${memo.cut_bytes} bytes. It drops ${plural(dropped, "byte")}.`),
    ]);
    return list;
  }
  list.push(
    ["Padding", prose(plural(SIZE - used(memo), "zero byte"))],
    ["First byte", code(`0x${hexByte(memo.first_byte).toUpperCase()}`)],
    ["Kind", prose(KINDS[memo.kind])],
  );
  if (memo.kind === "text") {
    list.push(["Text read back", memo.text ? code(visible(memo.text)) : el("span", "empty", "No text")]);
  }
  return list;
};

try {
  const demo = await loadDemo();
  let mode = "text";
  let last = null; // the last memo that the demo made

  const update = () => {
    const typed = input.value;
    let memo;
    try {
      memo = mode === "text" ? demo.memo_text(typed) : demo.memo_hex(typed);
    } catch (error) {
      last = null;
      values.replaceChildren();
      result.replaceChildren();
      bytesBox.hidden = true;
      setStatus(status, error.message);
      return;
    }
    last = memo;
    showValues(values, rows(memo, mode));
    const [state, sentence] = verdict(memo, mode, typed);
    result.className = `result ${state}`;
    result.textContent = sentence;
    bytesBox.hidden = memo.rejected;
    if (!memo.rejected) showDump(memo.bytes, used(memo));
    setStatus(status);
  };

  // A change of mode gives the same memo in the other form, when the demo can make it.
  const setMode = (next, value) => {
    if (value === undefined && next !== mode) {
      if (next === "hex") {
        const bytes = new TextEncoder().encode(input.value);
        value = last?.kind === "no-memo" ? "f6" : Array.from(bytes, hexByte).join(" ");
      } else {
        value = last?.kind === "text" ? last.text : "";
      }
    }
    mode = next;
    for (const radio of modes) radio.checked = radio.value === mode;
    input.setAttribute("aria-label", mode === "text" ? "Text" : "Bytes in hex");
    if (value !== undefined) input.value = value;
    update();
  };

  input.addEventListener("input", update);
  for (const radio of modes) radio.addEventListener("change", () => setMode(radio.value));
  for (const button of examples) {
    button.addEventListener("click", () => setMode(...EXAMPLES[button.dataset.memoExample]));
  }
  for (const control of [input, ...modes, ...examples]) control.disabled = false;
  update();
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
