// What a restore and a set-up have in common once the owner said yes. Only the build that can write has it.
import { Gate } from "../reader/gate.js";
import { md5 } from "../reader/md5.js";
import { follow } from "../reader/writer.js";

/** One for each connection. It opens after the yes, and once. */
export const closedGate = () => new Gate();

/**
 * After a cut the chip may still write its last block, and what arrives meanwhile it could lose. The time is no promise: a chip that is not
 * done by then ends in a failed connection before anything is written, and the owner starts again.
 */
export const settled = () => new Promise((done) => setTimeout(done, 1500));

/** Does all that the rules ask for, and gives their end. Until then the browser asks before it closes the page, and the screen stays on if it can. */
export async function write(work, { reader, gate }, sources, tell) {
  const awake = await navigator.wakeLock?.request("screen").catch(() => null);
  window.addEventListener("beforeunload", warn);
  try {
    const end = await follow(work, { reader, gate, sources, md5, tell });
    if (end.failed) console.error(end.failed); // the screen names no cause
    return end;
  } finally {
    window.removeEventListener("beforeunload", warn);
    awake?.release().catch(() => {});
  }
}

const warn = (event) => event.preventDefault();
