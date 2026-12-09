// Tests of the Testnet pill in scripts/testnet-pill.js, with a fake page and a fake clock. Run: node --test "tools/*.test.mjs"
import assert from "node:assert/strict";
import test from "node:test";
import { frame } from "../scripts/testnet.js";
import { mountPill } from "../scripts/testnet-pill.js";

const trailer = () => Object.assign(frame(new TextEncoder().encode("grpc-status: 0\r\n")), { 0: 0x80 });
const wait = (ms = 5) => new Promise((resolve) => setTimeout(resolve, ms));

// A fake page: elements that count writes of their text, a counting fetch and a clock that runs the timer on demand.
function setup(heights = [300], fail = false, delays = [], demo = true) { // fail: true, or the call number from which the server fails
  const els = [];
  const el = () => {
    const e = { dataset: {}, attrs: {}, on: {}, writes: 0, text: "", focus: () => (page.activeElement = e), append() {},
      setAttribute(k, v) { this.attrs[k] = v; }, removeAttribute(k) { delete this.attrs[k]; }, addEventListener(t, fn) { this.on[t] = fn; } };
    Object.defineProperty(e, "textContent", { get: () => e.text, set: (v) => ((e.text = v), e.writes++) });
    return e;
  };
  const page = { hidden: false, on: {}, activeElement: null, queries: [], placed: null, querySelector: (s) => (page.queries.push(s), s === ".demo:not(.tool) .demo-head" && demo ? { after: (e) => (page.placed = e) } : null), createElement: () => (els.push(el()), els.at(-1)), addEventListener: (t, fn) => (page.on[t] = fn), dispatchEvent: (e) => page.events.push(e) , events: [] };
  const calls = { fetch: 0, set: 0, clear: 0 };
  const fetchImpl = async () => {
    const n = calls.fetch++;
    const height = heights[Math.min(n, heights.length - 1)];
    await wait(delays[n] ?? 0);
    if (fail === true || (typeof fail === "number" && n >= fail)) return { ok: false, status: 503 };
    const chunks = [frame(Uint8Array.of(0x08, (height & 127) | 128, height >> 7)), trailer()];
    let i = 0;
    return { ok: true, status: 200, headers: new Headers(), body: { getReader: () => ({ read: async () => (i < 2 ? { value: chunks[i++], done: false } : { done: true }), cancel: async () => {} }) } };
  };
  const clock = { set: (fn) => ((calls.set++, (clock.fn = fn)), calls.set), clear: () => calls.clear++ };
  const pill = mountPill(page, fetchImpl, clock);
  return { page, pill, button: els[1], note: els[2], status: els[3], calls, clock };
}

test("the pill makes no request until a click, and the notice is visible before it", async () => {
  const { button, note, status, calls } = setup();
  await wait();
  assert.equal(calls.fetch + calls.set, 0);
  assert.match(note.text, /server sees your IP address/);
  assert.equal(button.attrs["aria-describedby"], note.id);
  assert.equal(status.attrs.role, "status");
  assert.deepEqual([status.className, button.className], ["status", "secondary"]); // the look of the demo
  assert.notEqual(status.id, "demo-status"); // the status of the demo stays its own
  button.on.click();
  await wait();
  assert.equal(status.text, "Testnet, block 300");
});

test("a click says it is connecting, and the button is disabled while it waits", async () => {
  const { button, status, calls } = setup([300], false, [20]);
  button.on.click();
  assert.equal(status.text, "Connecting to Testnet");
  assert.equal(button.attrs["aria-disabled"], "true");
  button.on.click();
  await wait(40);
  assert.equal(calls.fetch, 1);
});

test("after a success, focus moves to the status and the notice goes", async () => {
  const { page, button, note, status } = setup();
  page.activeElement = button;
  button.on.click();
  await wait();
  assert.equal(page.activeElement, status);
  assert.equal(status.tabIndex, -1);
  assert.equal(button.hidden, true);
  assert.equal(note.hidden, true);
});

test("the first result is announced, a refresh with the same block writes nothing", async () => {
  const { button, status, clock } = setup([300, 300, 301]);
  button.on.click();
  await wait();
  assert.equal(status.attrs["aria-live"], undefined);
  const writes = status.writes;
  clock.fn();
  await wait();
  assert.equal(status.writes, writes);
  assert.equal(status.attrs["aria-live"], "off");
  clock.fn();
  await wait();
  assert.equal(status.text, "Testnet, block 301");
});

test("a hidden page and a late answer", async () => {
  const { page, button, calls, clock } = setup();
  button.on.click();
  await wait();
  page.hidden = true;
  clock.fn();
  await wait();
  assert.equal(calls.fetch, 1);
  const cleared = calls.clear;
  page.on.visibilitychange();
  assert.equal(calls.clear, cleared + 1);
  page.hidden = false;
  page.on.visibilitychange();
  await wait();
  assert.equal(calls.fetch, 2);
  const late = setup([300, 301], false, [30, 0]);
  late.button.on.click();
  late.clock.fn();
  await wait(60);
  assert.equal(late.status.text, "Testnet, block 301");
});

test("a failure says so, shows the notice again, stops the refresh and a second click tries again", async () => {
  const { button, note, status, calls } = setup([300], true);
  button.on.click();
  await wait();
  assert.equal(status.text, "Testnet, no connection. The demos work offline.");
  assert.equal(status.dataset.state, "error");
  assert.equal(calls.clear, 2); // one when the click started the timer, one when the failure stopped it
  assert.equal(button.hidden, false);
  assert.equal(note.hidden, false);
  assert.equal(button.attrs["aria-disabled"], undefined);
  button.on.click();
  await wait();
  assert.equal(calls.fetch, 2);
});

test("an error after a success is announced again", async () => {
  const { button, status, clock } = setup([300], 2);
  button.on.click();
  await wait();
  clock.fn();
  await wait();
  assert.equal(status.attrs["aria-live"], "off");
  clock.fn();
  await wait();
  assert.equal(status.text, "Testnet, no connection. The demos work offline.");
  assert.equal(status.attrs["aria-live"], undefined);
});

test("the pill is only on a page with a demo, and a page without one makes no request", async () => {
  const none = setup([300], false, [], false);
  assert.equal(none.pill, null);
  assert.equal(none.calls.fetch + none.calls.set, 0);
});

test("the pill is mounted right after the head of the demo, and not in the header", () => {
  const { page, pill } = setup();
  assert.equal(page.placed, pill);
  assert.ok(page.queries.every((q) => !/header/.test(q)));
});

test("each height goes to the scan as an event, and none goes before a click", async () => {
  const { page, button } = setup([300, 301]);
  await wait();
  assert.equal(page.events.length, 0);
  button.on.click();
  await wait();
  assert.deepEqual(page.events.map((e) => [e.type, e.detail.height]), [["testnet-tip", 300]]);
});
