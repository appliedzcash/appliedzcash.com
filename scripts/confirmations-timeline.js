// The heights and the average times of a payment, for the demo of basics/confirmations/tutorial/.

export const BLOCK_SECONDS = 25; // ZIP 218, from NU7
export const EXPIRY_DELTA = 120; // ZIP 203, from NU7
export const MAX_HEIGHT = 499999999; // ZIP 203: the maximum expiry height

// The text of a number field as a whole number from min to MAX_HEIGHT.
export function whole(text, name, min) {
  const trimmed = text.trim();
  const value = Number(trimmed);
  if (!/^[0-9]+$/.test(trimmed) || value < min || value > MAX_HEIGHT) {
    throw new Error(`Enter a whole number from ${min} to ${MAX_HEIGHT} for ${name}. Use digits only.`);
  }
  return value;
}

// tip: the height of the last block. trusted and untrusted: the confirmations of the policy.
// The result has heights. With no expiry, expiry and differentNotes are null.
export function timeline({ tip, trusted, untrusted, expires }) {
  if (trusted > untrusted) {
    throw new Error("The number for trusted notes must be equal to or less than the number for untrusted notes.");
  }
  const target = tip + 1; // the next block, which is the first block that can contain the transaction
  const expiry = expires ? target + EXPIRY_DELTA : null;
  if (expiry > MAX_HEIGHT) throw new Error(`The expiry height is more than ${MAX_HEIGHT}. Enter a smaller height for the last block.`);
  return {
    mined: target,
    change: target + trusted - 1,
    payment: target + untrusted - 1,
    expiry,
    // The block at the expiry height must have the confirmations of the policy for untrusted notes.
    differentNotes: expires ? expiry + untrusted - 1 : null,
  };
}

// The average time of a number of blocks, for example "50 min 25 s".
export function duration(blocks) {
  const seconds = blocks * BLOCK_SECONDS;
  const parts = [[Math.floor(seconds / 3600), "h"], [Math.floor(seconds / 60) % 60, "min"], [seconds % 60, "s"]];
  return parts.filter(([n]) => n > 0).map(([n, unit]) => `${n} ${unit}`).join(" ") || "0 s";
}
