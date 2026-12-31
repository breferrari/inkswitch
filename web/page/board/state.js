// What the owner wants in the two slots: which firmware, its file and its name. It draws nothing, asks nobody, and what a file is or whether a name goes the rules have said before.

/** A file of the owner's own. No firmware can have such a name: the rules allow no space at its start. */
export const OWN = " own";

const nothing = () => ({ pick: null, file: null, name: "" });

export class Wanted {
  #boxes;

  /** For each slot: whether it is `whole`, what stands `against` that it stays, and its `name`. */
  constructor(slots) {
    this.slots = slots;
    this.#boxes = slots.map(nothing);
  }

  /** What is wanted in a slot: the `pick`, or null where nothing changes, its `file`, and the `name` that the owner typed. */
  at(i) {
    return this.#boxes[i];
  }

  /** Another pick needs another file, and has another name. */
  pick(i, pick) {
    this.#boxes[i] = { ...nothing(), pick };
  }

  give(i, file) {
    this.#boxes[i].file = file;
  }

  /** The file that was given is taken for what it is, and not for the firmware that was picked. */
  giveAsOwn(i, file) {
    this.#boxes[i] = { ...this.#boxes[i], pick: OWN, file };
  }

  rename(i, name) {
    this.#boxes[i].name = name;
  }

  /** The slot keeps what it has. If the other one then has to keep its own too, it does. */
  undo(i) {
    this.#boxes[i] = nothing();
    if (this.at(1 - i).pick && !this.may(1 - i)) this.#boxes[1 - i] = nothing();
  }

  stays(i) {
    return this.slots[i].whole && !this.slots[i].against;
  }

  /** Whether this slot can get another firmware. While one that starts is replaced, the other one has to. */
  may(i) {
    return !this.stays(i) || this.stays(1 - i) || Boolean(this.at(1 - i).pick);
  }

  /** Whether a firmware that cannot stay still needs others: one in its place, and one beside it if nothing there can stay either. */
  get isShort() {
    return this.slots.some(({ whole }, i) => whole && !this.stays(i) && !(this.at(i).pick && (this.stays(1 - i) || this.at(1 - i).pick)));
  }

  /** Whether the picked firmware still needs its file. */
  lacks(i) {
    return Boolean(this.at(i).pick) && !this.at(i).file;
  }

  /** The slots that get another firmware. */
  get changed() {
    return this.slots.map((_, i) => i).filter((i) => this.at(i).pick);
  }

  /** Whether an owner typed another name for one that stays. */
  get isRenamed() {
    return this.slots.some(({ name }, i) => this.stays(i) && !this.at(i).pick && this.at(i).name && this.at(i).name !== name);
  }

  /** Whether nothing is missing any more. `fault` is what stands against the names. */
  isReady(fault) {
    return (this.changed.length > 0 || this.isRenamed) && !this.isShort && !fault && !this.slots.some((_, i) => this.lacks(i));
  }

  /** The slots that hold a firmware afterwards. */
  get filled() {
    return this.slots.map((_, i) => i).filter((i) => this.at(i).pick || this.stays(i));
  }
}
