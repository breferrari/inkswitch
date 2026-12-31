// An emulated ESP32-S3 in download mode behind a socket on this computer, and a port to it as a browser gives one. No USB port is opened.
import { spawn } from "node:child_process";
import net from "node:net";

const at = process.argv.indexOf("--qemu"), qemu = at < 0 ? undefined : process.argv[at + 1];
if (!qemu) { console.error("name the emulator with --qemu"); process.exit(2); }
const sleep = ms => new Promise(done => setTimeout(done, ms));

/** `harm` may change what arrives, and `sending` sees what is sent and may shorten it. */
export class Port {
  constructor(number) { this.number = number; this.harm = this.sending = bytes => bytes; this.arrived = 0; }
  getInfo() { return {}; }
  async setSignals() {}
  async open() {
    const socket = this.socket ??= await new Promise((done, failed) => {
      const socket = net.connect(this.number, "127.0.0.1", () => done(socket)).on("error", failed);
    });
    socket.setNoDelay(true).removeAllListeners("data");
    this.readable = new ReadableStream({
      start: stream => {
        socket.on("data", bytes => { this.arrived += bytes.length; bytes = this.harm(bytes); if (bytes?.length) try { stream.enqueue(new Uint8Array(bytes)); } catch {} });
        this.gone = () => { try { stream.error(new DOMException("The device has been lost.", "NetworkError")); } catch {} };
        socket.once("close", () => { this.gone(); this.readable = this.writable = null; });
      },
    });
    this.writable = new WritableStream({ write: bytes => new Promise((done, failed) => socket.write(this.sending(bytes), error => error ? failed(error) : done())) });
  }
  async close() { this.readable = this.writable = null; }
}

export async function chip(file, machine = "x4pro") {
  const free = await new Promise(done => { const server = net.createServer().listen(0, "127.0.0.1", () => { const { port } = server.address(); server.close(() => done(port)); }); });
  const child = spawn(qemu, ["-machine", machine, "-display", "none", "-nic", "none", "-global", "driver=esp32s3.gpio,property=strap_mode,value=0x07",
    "-drive", `file=${file},if=mtd,format=raw`, "-serial", `tcp:127.0.0.1:${free},server=on,wait=off`], { stdio: "ignore" });
  const ended = new Promise(done => child.once("exit", done));
  await sleep(1500);
  return { port: new Port(free), end: () => { child.kill("SIGKILL"); return ended; } };
}
