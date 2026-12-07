import assert from "node:assert/strict";
import test from "node:test";
import { advancePayment, newPaymentState, REQUIRED_CONFIRMATIONS } from "../scripts/shop-payment-state.js";

test("a received payment is seen before it meets the shop's confirmation threshold", () => {
  const initial = newPaymentState();
  const seen = advancePayment(initial, "seen");
  assert.deepEqual(initial, { status: "waiting", confirmations: 0 });
  assert.deepEqual(seen, { status: "seen", confirmations: 1 });
  assert.throws(() => advancePayment(seen, "seen"), /only once/);
  assert.deepEqual(advancePayment(seen, "confirm", 8), { status: "seen", confirmations: 9 });
});

test("the payment is paid only when it reaches ten simulated confirmations", () => {
  const seen = advancePayment(newPaymentState(), "seen");
  const paid = advancePayment(seen, "confirm", REQUIRED_CONFIRMATIONS - seen.confirmations);
  assert.deepEqual(paid, { status: "paid", confirmations: 10 });
  assert.throws(() => advancePayment(paid, "confirm"), /must be seen/);
});

test("the simulation rejects invalid transitions and confirmation counts", () => {
  const waiting = newPaymentState();
  assert.throws(() => advancePayment(waiting, "confirm"), /must be seen/);
  assert.throws(() => advancePayment(advancePayment(waiting, "seen"), "confirm", 0), /positive whole number/);
  assert.deepEqual(advancePayment(waiting, "reset"), waiting);
});
