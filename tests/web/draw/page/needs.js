const ELSE = "Update the browser, or open this page in a current Chrome or Edge on a computer.";
const HANDHELD = "On an iPhone or iPad the game needs iOS 26 or iPadOS 26. Look in the settings under General, Software "
  + "Update. Another browser on the same device does not help. If there is no such update for it, open this page on a "
  + "computer.";
const MAC = "In Safari the game needs macOS 26. Update macOS, or open this page in a current Chrome or Edge.";
const PROBE = [0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0, 10, 27, 1, 25, 0, 31, 64, 0, 11, 253, 12,
  ...Array(16).fill(0), 26, 11];

const text = () => navigator.userAgent ?? "";
export const handheld = () => /iPhone|iPad|iPod/.test(text())
  || (/Macintosh/.test(text()) && navigator.maxTouchPoints > 1);
const instead = () => {
  if (handheld()) return HANDHELD;
  return /Safari\//.test(text()) && !/Chrom|Edg/.test(text()) ? MAC : ELSE;
};
const reads = () => {
  try { return WebAssembly.validate(new Uint8Array(PROBE)); } catch { return false; }
};

export const needs = async () => {
  if (!isSecureContext) {
    throw new Error("Browsers show this game only at an address that begins with https://. "
      + "Put https:// in front of the address of this page and open it again.");
  }
  if (!navigator.gpu) throw new Error(`This browser cannot show the game, because it has no WebGPU. ${instead()}`);
  if (!reads()) throw new Error(`This browser is too old for the game. ${instead()}`);
  if (await navigator.gpu.requestAdapter()) return;
  if (handheld()) throw new Error(`This device does not let the game draw. ${HANDHELD}`);
  throw new Error("WebGPU finds no graphics card here. Turn on graphics acceleration in the settings of the browser "
    + "under System, start the browser again and load this page once more. An old driver can be the reason too.");
};
export const plain = (error) => {
  if (error instanceof WebAssembly.CompileError || error instanceof WebAssembly.LinkError) {
    return `This browser cannot read the program of the game (${error.message}). ${instead()}`;
  }
  return error?.message ?? String(error);
};
export const part = (loading) => loading.catch((error) => {
  console.warn(error);
  throw new Error("A part of the page could not be loaded. Look at your connection and load the page again.");
});
