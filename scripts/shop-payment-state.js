export const REQUIRED_CONFIRMATIONS = 10;

export function newPaymentState() {
  return { status: "waiting", confirmations: 0 };
}

export function advancePayment(state, action, confirmations = 1) {
  if (action === "seen") {
    if (state.status !== "waiting") throw new Error("A payment can be seen only once.");
    return { status: "seen", confirmations: 1 };
  }
  if (action === "confirm") {
    if (state.status !== "seen") throw new Error("A payment must be seen before it gets confirmations.");
    if (!Number.isInteger(confirmations) || confirmations < 1) {
      throw new Error("The number of confirmations must be a positive whole number.");
    }
    const total = Math.min(REQUIRED_CONFIRMATIONS, state.confirmations + confirmations);
    return { status: total === REQUIRED_CONFIRMATIONS ? "paid" : "seen", confirmations: total };
  }
  if (action === "reset") return newPaymentState();
  throw new Error(`Unknown payment action: ${action}.`);
}
