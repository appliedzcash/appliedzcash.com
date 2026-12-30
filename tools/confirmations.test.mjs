// Tests of the heights and the times in scripts/confirmations-timeline.js.
// Run: node --test "tools/*.test.mjs"
import assert from "node:assert/strict";
import test from "node:test";
import { duration, timeline, whole } from "../scripts/confirmations-timeline.js";

const DEFAULTS = { tip: 3_600_000, trusted: 3, untrusted: 10, expires: true };

test("the default policy gives the heights of the reference page", () => {
  assert.deepEqual(timeline(DEFAULTS), {
    mined: 3_600_001, change: 3_600_003, payment: 3_600_010, expiry: 3_600_121, differentNotes: 3_600_130,
  });
});

test("one confirmation is the block of the transaction, and the wait for different notes ends at the expiry height", () => {
  const { mined, change, payment, expiry, differentNotes } = timeline({ ...DEFAULTS, trusted: 1, untrusted: 1 });
  assert.deepEqual([change, payment, differentNotes], [mined, mined, expiry]);
});

test("the wait for different notes uses the number for untrusted notes", () => {
  assert.equal(timeline({ ...DEFAULTS, untrusted: 20 }).differentNotes, 3_600_140);
  assert.equal(timeline({ ...DEFAULTS, trusted: 9 }).differentNotes, 3_600_130);
});

test("with no expiry, there is no expiry height and no height for different notes", () => {
  const { payment, expiry, differentNotes } = timeline({ ...DEFAULTS, expires: false });
  assert.deepEqual([payment, expiry, differentNotes], [3_600_010, null, null]);
});

test("an expiry height above the maximum and a policy in the incorrect order are errors", () => {
  assert.equal(timeline({ ...DEFAULTS, tip: 499_999_878 }).expiry, 499_999_999);
  assert.throws(() => timeline({ ...DEFAULTS, tip: 499_999_879 }), /more than 499999999/);
  assert.equal(timeline({ ...DEFAULTS, tip: 499_999_879, expires: false }).expiry, null);
  assert.throws(() => timeline({ ...DEFAULTS, trusted: 11 }), /for trusted notes must be equal to or less than the number for untrusted notes/);
  assert.equal(timeline({ ...DEFAULTS, trusted: 10 }).change, 3_600_010);
});

test("a number field accepts digits from the minimum to the maximum only", () => {
  assert.deepEqual([whole(" 10 ", "x", 1), whole("1", "x", 1), whole("499999999", "x", 1)], [10, 1, 499_999_999]);
  for (const text of ["", " ", "0", "-1", "1.5", "1e3", "0x10", "3,600,000", "ten", "500000000"]) {
    assert.throws(() => whole(text, "the last block", 1), /from 1 to 499999999 for the last block\. Use digits only\.$/, `"${text}"`);
  }
});

test("the time is 25 seconds for each block", () => {
  const want = { 0: "0 s", 1: "25 s", 2: "50 s", 3: "1 min 15 s", 10: "4 min 10 s", 121: "50 min 25 s", 130: "54 min 10 s", 144: "1 h", 145: "1 h 25 s", 3599: "24 h 59 min 35 s" };
  for (const [blocks, text] of Object.entries(want)) assert.equal(duration(Number(blocks)), text);
});
