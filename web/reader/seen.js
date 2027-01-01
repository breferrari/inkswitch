// What was read of a connected reader's flash so far, so that the rest is enough for a backup. It holds good while the reader stays connected and nothing is written.
export class Seen {
  #parts = []; // [where it begins, its bytes]

  keep(at, bytes) { this.#parts.push([at, bytes]); }

  forget() { this.#parts = []; }

  get isEmpty() { return !this.#parts.length; }

  /** The first `size` bytes of the flash. The reader is asked only for what is not here. `progress(done, all)` counts what is asked for. */
  async whole(reader, size, progress = () => {}) {
    const flash = new Uint8Array(size), gaps = [];
    let end = 0;
    for (const [at, bytes] of this.#parts.toSorted(([one], [other]) => one - other)) {
      flash.set(bytes, at);
      if (at > end) gaps.push([end, at - end]);
      end = Math.max(end, at + bytes.length);
    }
    if (end < size) gaps.push([end, size - end]);
    const all = gaps.reduce((sum, [, length]) => sum + length, 0);
    let before = 0;
    for (const [at, length] of gaps) {
      flash.set(await reader.read(length, (done) => progress(before + done, all), at), at);
      before += length;
    }
    return flash;
  }
}
