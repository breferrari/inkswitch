// Looks at a connected reader: asks it what the shared rules want to know. It decides nothing.
import { OtherChip } from "./reader.js";

/** The answer to one question of the rules, as bytes. */
async function answer(reader, { kind, offset, length }) {
  if (kind === "security") return reader.securityInfo();
  if (kind === "flash") return reader.read(length, undefined, offset);
  const word = kind === "flash-id" ? await reader.flashId() : await reader.word(offset);
  return Uint8Array.from({ length }, (_, i) => (word >>> (8 * i)) & 0xff);
}

/**
 * `check` is the object of the rules. Gives what it found. If the chip says no to a question, that is an answer too, and the
 * rules know what follows. Silence is none: a loose cable looks like it, so this ends with an error.
 */
export async function look(reader, check) {
  try {
    await reader.detect();
  } catch (error) {
    if (error instanceof OtherChip) return { stop: "other-reader", reasons: [error.message], notes: [], slots: [] };
    throw error;
  }
  let stub = false;
  for (let question = check.next(); question; question = check.next()) {
    let bytes;
    try {
      // The locks come first, from the chip's own ROM. A locked chip may not take the stub.
      if (question.kind !== "security" && !stub) {
        await reader.startStub();
        stub = true;
      }
      bytes = await answer(reader, question);
    } catch (error) {
      if (!reader.refused(error)) throw error;
    }
    check.answer(bytes);
  }
  return check.found();
}

/** The name of the file that is in a slot, if it was released for another model. The slots are read only if a file has their length. */
export async function madeForAnother(reader, slots, lists) {
  for (const { offset, length } of slots) {
    if (!length || !lists.has_length(length)) continue;
    const sum = await crypto.subtle.digest("SHA-256", await reader.read(length, undefined, offset));
    const name = lists.for_another(new Uint8Array(sum));
    if (name) return name;
  }
  return null;
}
