import { loadDemo } from "./wasm.js";
import { advancePayment, newPaymentState, REQUIRED_CONFIRMATIONS } from "./shop-payment-state.js";
import { setStatus, showValues } from "./values.js";

const $ = (id) => document.getElementById(id);
const order = $("order-input");
const amount = $("amount-input");
const values = $("payment-values");
const qr = $("payment-qr");
const status = $("demo-status");
const paymentState = $("payment-state");
const simulate = $("simulate-payment");
const confirm = $("confirm-payment");
const reset = $("reset-payment");

let state = newPaymentState();
let requestReady = false;

function renderPayment() {
  if (state.status === "waiting") paymentState.textContent = "No payment received.";
  if (state.status === "seen") {
    paymentState.textContent = `Seen in the simulation: ${state.confirmations} of ${REQUIRED_CONFIRMATIONS} confirmations.`;
  }
  if (state.status === "paid") {
    paymentState.textContent = `Paid in the simulation: ${state.confirmations} of ${REQUIRED_CONFIRMATIONS} confirmations. No chain was checked.`;
  }
  simulate.disabled = !requestReady || state.status !== "waiting";
  confirm.disabled = state.status !== "seen";
  confirm.textContent = `Simulate ${REQUIRED_CONFIRMATIONS - state.confirmations} more confirmations`;
  reset.disabled = false;
}

try {
  const demo = await loadDemo();
  // The order number is the address index, so each order gets its own address.
  const update = () => {
    state = newPaymentState();
    requestReady = false;
    try {
      const orderNumber = order.value.trim();
      if (!orderNumber) throw new Error("Enter an order number.");
      if (!/^[0-9]+$/.test(orderNumber)) throw new Error("Enter an order number in digits.");
      const zec = amount.value.trim();
      if (!zec) throw new Error("Enter an amount in ZEC.");
      if (!/^[0-9]+(\.[0-9]{1,8})?$/.test(zec) || Number(zec) <= 0) {
        throw new Error("Enter an amount in ZEC with 8 decimal places or fewer.");
      }
      const orderAddress = demo.customer_addresses(Number(orderNumber), 1).addresses[0];
      const link = demo.payment_link(orderAddress, zec, `Order ${orderNumber}`, "Demo shop", `Order ${orderNumber}`);
      showValues(values, [["Address of the order", orderAddress], ["ZIP 321 URI", link.uri]]);
      qr.innerHTML = link.qr_svg;
      if (!link.qr_svg) qr.textContent = "The URI is too long for a QR code. Copy the URI.";
      setStatus(status);
      requestReady = true;
    } catch (error) {
      values.replaceChildren();
      qr.replaceChildren();
      setStatus(status, error.message);
    }
    renderPayment();
  };

  order.addEventListener("input", update);
  amount.addEventListener("input", update);
  simulate.addEventListener("click", () => {
    state = advancePayment(state, "seen");
    renderPayment();
  });
  confirm.addEventListener("click", () => {
    state = advancePayment(state, "confirm", REQUIRED_CONFIRMATIONS - state.confirmations);
    renderPayment();
  });
  reset.addEventListener("click", () => {
    state = advancePayment(state, "reset");
    renderPayment();
  });
  for (const element of [order, amount, simulate, confirm, reset]) element.disabled = false;
  update();
} catch (error) {
  setStatus(status, `the browser cannot load the WASM module (${error.message}).`);
}
