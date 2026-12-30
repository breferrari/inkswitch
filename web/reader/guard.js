// Decides what may be sent to a reader. Every command goes through here, and what is not on the list is refused before it leaves.
// None of it writes the flash. The page that will write has to bring a gate for that.

export const COMMAND = {
  memBegin: 0x05, memEnd: 0x06, memData: 0x07, // the stub, into the chip's memory
  sync: 0x08, writeRegister: 0x09, readRegister: 0x0a, spiAttach: 0x0d, md5: 0x13, securityInfo: 0x14, readFlash: 0xd2,
};

// ESP32-S3 technical reference manual, "Low-power Management": the RTC watchdog and the super watchdog.
const RTC = 0x60008000;
export const WATCHDOG = { config: RTC + 0x98, timeout: RTC + 0x9c, lock: RTC + 0xb0, key: 0x50d83aa1 };
export const SUPER = { config: RTC + 0xb4, lock: RTC + 0xb8, key: 0x8f1d312a, feedsItself: 0x80000000 };
const WATCHDOGS = new Set([WATCHDOG.config, WATCHDOG.timeout, WATCHDOG.lock, SUPER.config, SUPER.lock]);

// The controller of the flash, by the same manual, "SPI Controller": SPI1.
const FLASH = 0x60002000;
const CONTROLLER = { command: FLASH, user: FLASH + 0x18, user2: FLASH + 0x20, answerBits: FLASH + 0x28, answer: FLASH + 0x58 };
const ASK = 1 << 18, READ_ID = 0x9f; // READ_ID is the flash chip's own opcode

const word = (data, at) => new DataView(data.buffer, data.byteOffset, data.byteLength).getUint32(at, true);
const refuse = (why) => { throw new Error(`refused: ${why}`); };
const hex = (value) => `0x${value.toString(16)}`;

/** Wraps the library's loader and gives it back, with `word` and `flashId` as two more questions. A `gate` may let some more commands pass, and the page that reads has none. */
export function guard(loader, gate = null) {
  const allowed = new Set(Object.values(COMMAND));
  const send = loader.command.bind(loader);
  let next = null; // the writes to the controller that may still come, in their order

  loader.command = (code = null, data = new Uint8Array(0), ...rest) => {
    if (code !== null && !allowed.has(code) && !gate?.check(code, data)) refuse(`command ${hex(code)}`);
    if (code === COMMAND.writeRegister) registers(data);
    // Between the writes the question only reads registers. Anything else ends it.
    else if (code !== null && code !== COMMAND.readRegister) next = null;
    return send(code, data, ...rest);
  };

  function registers(data) {
    // One command may hold several writes, of 16 bytes each: address, value, mask, delay.
    if (data.length === 0 || data.length % 16) refuse("a register write of an unknown form");
    const wanted = next?.shift();
    if (wanted && data.length === 16 && [...wanted, 0xffffffff, 0].every((value, i) => word(data, i * 4) === value)) return;
    next = null;
    for (let at = 0; at < data.length; at += 16) if (!WATCHDOGS.has(word(data, at))) refuse(`a write to ${hex(word(data, at))}`);
  }

  /** A word of the chip's memory or fuses. The library's own readReg gives 0 if the chip refuses, and 0 in a fuse means open. */
  loader.word = async (address, patience) => {
    const bytes = new Uint8Array(4);
    new DataView(bytes.buffer).setUint32(0, address, true);
    return (await loader.checkCommand("read target memory", COMMAND.readRegister, bytes, 0, 0, patience)) >>> 0;
  };

  /**
   * The flash chip's id. Neither the chip nor the stub has a command for it, so it is asked through the controller, whose registers
   * could erase as well. They are open for seven writes in this order, as esptool sends them, and for nothing else: five with the
   * values below, and two that put back what was read before, also after a failure.
   */
  loader.flashId = async () => {
    const before = [];
    const putBack = async () => {
      for (const [register, value] of before) await loader.writeReg(register, value);
    };
    for (const register of [CONTROLLER.user, CONTROLLER.user2]) before.push([register, await loader.word(register)]);
    const writes = [
      [CONTROLLER.answerBits, 24 - 1],
      [CONTROLLER.user, ((1 << 31) | (1 << 28)) >>> 0], // a command, and an answer. No address, and no data
      [CONTROLLER.user2, (7 << 28) | READ_ID], // the command has 8 bits
      [CONTROLLER.answer, 0],
      [CONTROLLER.command, ASK],
    ];
    next = [...writes, ...before].map(([register, value]) => [register, value]);
    try {
      for (const [register, value] of writes) await loader.writeReg(register, value);
      for (let tries = 0; (await loader.word(CONTROLLER.command)) & ASK; ) if (++tries === 10) throw new Error("the flash chip gives no id");
      const id = await loader.word(CONTROLLER.answer);
      await putBack();
      return id;
    } catch (error) {
      next = before.map((write) => [...write]);
      await putBack().catch(() => {});
      throw error;
    } finally {
      next = null;
    }
  };

  return loader;
}
