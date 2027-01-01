// Looks at a connected reader: asks it what the shared rules want to know. It decides nothing.
import { OtherChip } from "./reader.js";

/** The answer to one question of the rules, as bytes. */
async function answer(reader, { kind, offset, length }, progress) {
  if (kind === "security") return reader.securityInfo();
  if (kind === "flash") return reader.read(length, progress, offset);
  const word = kind === "flash-id" ? await reader.flashId() : await reader.word(offset);
  return Uint8Array.from({ length }, (_, i) => (word >>> (8 * i)) & 0xff);
}

/**
 * `check` is the object of the rules, and `slow()` hears of a reader that gets a second try. Gives what it found. If the chip says no to a question, that is an answer too, and the
 * rules know what follows. Silence is none: a loose cable looks like it, so this ends with an error. `seen` keeps what was read of the flash.
 */
export async function look(reader, check, slow, seen) {
  try {
    await reader.detect();
  } catch (error) {
    if (error instanceof OtherChip) return { stop: "other-reader", reasons: [error.message], notes: [] };
    throw error;
  }
  let stub = false;
  await ask(reader, check, async ({ kind }) => {
    // The locks come first, from the chip's own ROM. A locked chip may not take the stub.
    if (kind === "security" || stub) return;
    await reader.startStub(slow);
    stub = true;
  }, undefined, seen);
  return check.found();
}

/** Goes on after `look`, to what is in the slots. `progress(slot, done, all)` hears of each piece of a firmware, and may throw to end it. */
export async function lookCloser(reader, check, progress, seen) {
  check.look_closer();
  await ask(reader, check, ({ slot, length }) => slot != null && progress(slot, 0, length), progress, seen);
  return check.overview();
}

/** Asks the reader all that an object of the rules wants to know. */
export async function ask(reader, check, before = () => {}, progress = () => {}, seen = null) {
  for (let question = check.next(); question; question = check.next()) {
    const { slot } = question;
    let bytes;
    try {
      await before(question);
      bytes = await answer(reader, question, (done, all) => slot != null && progress(slot, done, all));
      if (question.kind === "flash") seen?.keep(question.offset, bytes);
    } catch (error) {
      if (!reader.refused(error)) throw error;
    }
    check.answer(bytes);
  }
}
