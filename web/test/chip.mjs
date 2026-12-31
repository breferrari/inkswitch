// A made chip: it answers the commands of the ESP32-S3's ROM and of the stub, as far as the page uses them, from a flash in memory.
// It is no proof of what a real chip does. It lets a test put any reader before the page, and see each byte that the page sends.
import { createHash } from "node:crypto";

const END = 0xc0, ESCAPE = 0xdb;
const FLASH = 0x60002000; // the controller of the flash, whose registers are asked for the flash's id
const word = (data, at) => (data.length >= at + 4 ? data.readUInt32LE(at) : 0);
const words = (...values) => Buffer.from(Uint32Array.from(values).buffer);
const framed = (bytes) => Buffer.from([END, ...[...bytes].flatMap((byte) => (byte === END ? [ESCAPE, 0xdc] : byte === ESCAPE ? [ESCAPE, 0xdd] : [byte])), END]);

export class Chip {
  /** `registers` maps addresses to values. `refuses(op, data)` says no to a command, and `silent(op, data)` leaves it without an answer.
   * `harm(bytes)` gives what arrives of a packet of a read. */
  constructor({ flash, registers = {}, flags = 0, chip = 9, id = 0x184020, refuses = () => false, silent = () => false, harm = (bytes) => bytes }) {
    Object.assign(this, { flash, flags, chip, id, refuses, silent, harm, registers: new Map(Object.entries(registers).map(([at, value]) => [Number(at), value])) });
    this.commands = []; // each command that came: { op, data }
    this.stub = false;
    this.waiting = Buffer.alloc(0);
    this.reading = null;
    this.send = () => {};
  }

  /** What the page sent. */
  receive(bytes) {
    this.waiting = Buffer.concat([this.waiting, bytes]);
    for (let from; (from = this.waiting.indexOf(END)) >= 0; ) {
      const to = this.waiting.indexOf(END, from + 1);
      if (to < 0) return;
      const packet = [];
      for (let i = from + 1; i < to; i++) packet.push(this.waiting[i] === ESCAPE ? (this.waiting[++i] === 0xdc ? END : ESCAPE) : this.waiting[i]);
      this.waiting = this.waiting.subarray(to + 1);
      if (packet.length) this.#packet(Buffer.from(packet));
    }
  }

  #packet(packet) {
    if (this.reading) return this.#more(packet);
    if (packet.length < 8) return; // what ends a read that has ended already
    const op = packet[1], data = packet.subarray(8);
    this.commands.push({ op, data });
    if (this.silent(op, data)) return;
    if (this.refuses(op, data)) return this.#answer(op, 0, Buffer.alloc(0), [1, 5]);
    if (op === 0x08) for (let i = 0; i < 8; i++) this.#answer(op, this.stub ? 0 : 0x20120707);
    else if (op === 0x0a) this.#answer(op, this.#register(word(data, 0)));
    else if (op === 0x09) {
      this.registers.set(word(data, 0), word(data, 4));
      this.#answer(op);
    } else if (op === 0x14) this.#answer(op, 0, Buffer.concat([words(this.flags), Buffer.from([0, 0, 0, 0, 0, 0, 0, 12]), words(this.chip, 0)]));
    else if ([0x05, 0x07, 0x0d].includes(op)) this.#answer(op);
    else if (op === 0x06) {
      this.stub = true;
      this.#answer(op);
      this.send(framed(Buffer.from("OHAI")));
    } else if (op === 0x02 && this.stub) {
      const [size, , , at] = [0, 4, 8, 12].map((from) => word(data, from));
      this.flash.fill(0xff, at, at + size);
      this.writing = at;
      this.#answer(op);
    } else if (op === 0x03 && this.stub) {
      // As in the real one, a block goes behind the last one, whatever its number.
      this.writing += data.subarray(16).copy(this.flash, this.writing);
      this.#answer(op);
    } else if (op === 0x13) this.#answer(op, 0, createHash("md5").update(this.#range(data)).digest());
    else if (op === 0xd2 && this.stub) {
      this.#answer(op);
      this.reading = { bytes: this.#range(data), sent: 0, told: 0, block: word(data, 8) };
      this.#more();
    } else this.#answer(op, 0, Buffer.alloc(0), [1, 5]);
  }

  #range(data) { return this.flash.subarray(word(data, 0), word(data, 0) + word(data, 4)); }

  #register(at) {
    if (at === FLASH) return 0; // the question for the id is done at once
    if (at === FLASH + 0x58) return this.id;
    return this.registers.get(at) ?? 0;
  }

  /** All packets of a piece go at once, and its MD5 when the page says that they arrived. The stub waits for a word on each, which would be slow here: tests/browser/emulated_test.mjs has the real one. */
  #more(packet) {
    const now = this.reading;
    if (packet && packet.length !== 4) return void (this.reading = null); // so ends the stub a read that broke
    if (packet) now.told = word(packet, 0);
    const packets = [];
    while (now.sent < now.bytes.length) packets.push(this.harm(framed(now.bytes.subarray(now.sent, (now.sent += now.block)))));
    if (packets.length) this.send(Buffer.concat(packets)); // in one go: a write for each of a thousand keeps the browser from the other pages of a test
    if (now.told < now.bytes.length) return;
    this.reading = null;
    this.send(framed(createHash("md5").update(now.bytes).digest()));
  }

  #answer(op, value = 0, data = Buffer.alloc(0), status = [0, 0]) {
    const body = Buffer.concat([data, Buffer.from(status)]), head = Buffer.alloc(8);
    head[0] = 1;
    head[1] = op;
    head.writeUInt16LE(body.length, 2);
    head.writeUInt32LE(value >>> 0, 4);
    this.send(framed(Buffer.concat([head, body])));
  }
}
