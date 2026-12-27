Date: 2026-12-27

# Research: which stack for the installer

Question: which stack is best engineered, and which is easiest for ordinary users to adopt, for an installer that backs up, checks, writes and restores the 16 MB flash of an Xteink X4 Pro (ESP32-S3, native USB-Serial/JTAG)?

This note builds on [research-installer.md](./research-installer.md), called "the first note" here, and does not repeat its evidence. The commands are in [contracts/installer-cli.md](./contracts/installer-cli.md). "As of" means 2026-12-27. Text marked "Inference" is a conclusion from the cited sources. Nothing was run, built or tried on a reader for this note.

## Answer

- **Easiest to adopt: a web page on esptool-js.** Nothing to install on macOS or Windows beyond a browser. CrossPoint recommends this way, and readers' owners already use it. It works in Chrome and Edge, and since May 2026 in desktop Firefox. It does not work in Safari or on iOS.
- **Best covered for the whole contract today: esptool 5.7.0 as a separate program.** It is the only release with every relevant fix. Its cost is Python, or a second download, for people who have neither.
- **The cleanest single file to ship: Rust on espflash**, but not on its latest release. Fixes that matter for a long backup over this USB port are on main and not in 4.7.0. Unsigned binaries also meet warnings on macOS and Windows.
- **One Rust core for the command line and the browser does not exist ready-made.** No maintained WebSerial transport for espflash was found. One project does share a core between a page, a desktop app and a command line, in TypeScript.
- **No stack makes an eFuse burn impossible by itself.** All three libraries can write chip registers, and that is how a fuse is burned. The guarantee has to come from the installer's own narrow layer and a check on it.
- **There is a close precedent.** An MIT project for the same reader has both a web page on esptool-js and a Python script that runs esptool. Both do the same steps, and the web page is tested against a fake chip.

## Comparison

As of 2026-12-27. The sections below hold the sources.

| Shape | 1. Operations | 2. Adoption | 3. 16 MB backup | 4. Safety | 5. Upkeep and licence | 6. Tests without a reader | 7. Known to these users |
|---|---|---|---|---|---|---|---|
| A. Python, esptool as a program | All, in the release | Python and pip, or esptool's signed binary beside the tool | Plain file. 53 s reported on one X4 Pro | Allow-list of subcommands. esptool also ships espefuse | GPL, kept separate. Backed by Espressif | Fake esptool, or QEMU over a socket | CrossPoint's command-line way |
| B. Rust on espflash | All, but key fixes only on main | One file. Warnings if unsigned | Plain file | Must hide `write_efuse` and register writes | MIT or Apache-2.0. Follow its API | Fake chip on a pseudo-terminal (Unix) | Used by two Rust firmware projects |
| C. Web page on esptool-js | All, with workarounds for reads and watchdogs | Nothing to install. No Safari, no iOS | In memory, then a download. Needs small pieces and retries | No burn function, but register writes. Can be self-hosted | Apache-2.0. Backed by Espressif, mostly one author | Fake chip under the real library | The way CrossPoint recommends |
| D. Rust core, native and WebAssembly | Core usable, transport to be written | As B and C | As B and C | As B and C | Own transport to maintain | As B, for the core | None found |
| E. Page and command line, sharing a spec and test data | As A or B, plus C | Each user picks | As A or B, plus C | Two places to keep safe | Two code bases | Same test data in both | One X4 Pro project does this |
| F. One TypeScript core for page, desktop and command line | Reads, writes, MD5, registers | Page, or a download | Pieces with retries built in | As C | MIT. Nearly all by one person | Mock port | Not found in reader projects |

## 1. Can it do every operation

The first note shows that all three libraries read, write, hash on the chip and read registers. This section adds the state of the fixes.

| | esptool 5.7.0 | espflash 4.7.0 | espflash main | esptool-js 0.8.0 |
|---|---|---|---|---|
| Read to the last byte of 16 MB | fixed | fixed (inference) | fixed (inference) | fixed (inference) |
| Brownout fix in the stub | yes | no | yes | no |
| Both watchdogs off during a read | yes | no | yes | no |
| USB and download-mode fuses | registers | named fields | named fields | registers |
| Flash parameters kept | default | bytes written as given | same | default |

**End of flash.** The new stub uses 4-byte addresses only above 16 MB. That test is already in the library version that stub 1.4.1 and 1.5.0 use ([flash.c L101](https://github.com/espressif/esp-stub-lib/blob/26e5798f1d9ab335072fa87102ec3314f87024a7/src/flash.c#L101)). espflash 4.7.0 has stub 1.4.1 ([changelog](https://github.com/esp-rs/espflash/blob/v4.7.0/CHANGELOG.md), entry 1060). esptool-js 0.8.0 asks for `^1.5.0` ([package.json](https://github.com/espressif/esptool-js/blob/v0.8.0/package.json)). Inference: none of them takes the faulty path on a 16 MB chip.

**Brownout.** The fix is one commit in the stub library ([91e85dc](https://github.com/espressif/esp-stub-lib/commit/91e85dc3b84abdaf398773170c237e7056ce0906)). The library version in stub 1.4.1 and 1.5.0 is 12 commits behind it ([comparison](https://github.com/espressif/esp-stub-lib/compare/91e85dc3b84abdaf398773170c237e7056ce0906...26e5798f1d9ab335072fa87102ec3314f87024a7)). This confirms what the first note inferred for esptool-js. Stub 2.0.0 has the fix, and espflash main uses 2.0.0 ([changelog on main L72](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/CHANGELOG.md?plain=1#L72)). The range `^1.5.0` does not allow 2.x, so a page has to wait for esptool-js or replace the stub itself.

**Watchdogs.** The earlier firmware can leave a watchdog running that resets the chip in the middle of a transfer.

- esptool turns them off for the ESP32-S3 when it connects ([esp32s3.py L313-L331](https://github.com/espressif/esptool/blob/v5.7.0/esptool/targets/esp32s3.py#L313-L331)).
- espflash 4.7.0 turns off only the RTC watchdog, and only when it starts to flash ([flash_target/esp32.rs L77-L106](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/target/flash_target/esp32.rs#L77-L106)). Main does it for every command, and handles the second watchdog too ([changelog on main L84](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/CHANGELOG.md?plain=1#L84)). A backup is a long read, so this concerns it directly.
- esptool-js 0.8.0 does nothing about them after connecting to an ESP32-S3 ([esp32s3.ts, `postConnect`](https://github.com/espressif/esptool-js/blob/v0.8.0/src/targets/esp32s3.ts)). CrossPoint added it in its own code ([flasher.js L630-L649](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.js#L630-L649)).

**Fuses.** espflash has named fields for all the USB and download-mode fuses in the first note's table ([esp32s3.rs L298-L349](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/target/efuse/esp32s3.rs#L298-L349)). With esptool the installer would use `read-mem` ([cmds.py L595](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L595)). In a page it is `readReg` ([esploader.ts L439](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L439)). One X4 Pro page already refuses when these reads fail, but it reads only secure boot and flash encryption ([efuse.ts](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/flasher/src/efuse.ts)).

**Flash parameters.** espflash's `write_bin_to_flash` writes the given bytes and only pads the end to four bytes ([L1186-L1213](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/flasher/mod.rs#L1186-L1213)). esptool-js returns the image unchanged when all three settings are `keep` ([L1791-L1809](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L1791-L1809)).

**Entering download mode.** All three have a reset for USB-Serial/JTAG. Reports on the X4 Pro disagree about the Power button:

- One project says no buttons are needed, and its command-line backup and flash ran on a reader ([ha-paper README L13-L20, L49](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/README.md?plain=1#L13-L20)).
- Two others say to hold Power through the flashing, because nothing else keeps the reader on ([papyrix-flasher README](https://github.com/bigbag/papyrix-flasher/blob/5fac12d99dd6aecedab4c35c440bac33a8517c57/README.md), [PaperPaw README L176](https://github.com/hthoene/paperpaw/blob/1a2e97b2c379a3d77000c5ef79f80d89556cc23a/shells/xteink/README.md?plain=1#L176)).

This affects every stack in the same way.

## 2. What a user must install

### The port itself

- **Windows:** Windows has a built-in driver for serial devices of the USB CDC class ([Microsoft](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/usb-driver-installation-based-on-compatible-ids)). Espressif's page for this port names no extra driver, only the `COM` port that appears ([ESP-IDF](https://docs.espressif.com/projects/esp-idf/en/v5.5/esp32s3/api-guides/usb-serial-jtag-console.html)).
- **macOS:** the same page names only the `/dev/cu*` port.
- **Linux:** the user needs access to the port in every shape, the web page included. Owners of these readers hit this with Chrome and solved it with the `dialout` or `uucp` group, or a udev rule. Browsers installed as Flatpaks had further trouble ([xteink-flasher issue 4](https://github.com/crosspoint-reader/xteink-flasher/issues/4)).

### Browsers with WebSerial

From MDN's compatibility data of 2026-12-25 ([Serial.json](https://github.com/mdn/browser-compat-data/blob/7944de4fe6bee415fe9a593b2dc58428181bc292/api/Serial.json)):

| Browser | WebSerial |
|---|---|
| Chrome and Edge on a computer | since 89 |
| Firefox on a computer | since 151, released 2026-05-19 |
| Chrome on Android | since 148, see below |
| Firefox on Android | no |
| Safari on macOS and iOS | no |

- **Firefox** asks the user to add a permission for the site before the choice of port. It is off by default where a company manages Firefox by policy ([Mozilla](https://hacks.mozilla.org/2026/05/web-serial-support-in-firefox/)). A reader's owner reported a normal flash of CrossPoint's page with Firefox 151 ([issue 2200](https://github.com/crosspoint-reader/crosspoint-reader/issues/2200)). CrossPoint's page still names only Chrome and Edge ([FlashTools.jsx L1085](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/pages/install/FlashTools.jsx#L1085)).
- **Safari:** WebKit's position on the API is "oppose" ([WebKit issue 199](https://github.com/WebKit/standards-positions/issues/199)). A Mac owner needs a second browser.
- **Android:** in the announcement a Chromium developer ties wired ports to Android 17, and to devices set up to offer them. Others get an empty list ([blink-dev](https://groups.google.com/a/chromium.org/g/blink-dev/c/HBJ-uYFvkpM)). esptool-js also names WebUSB with a compatibility layer for Android ([README L3](https://github.com/espressif/esptool-js/blob/v0.8.0/README.md?plain=1#L3)).

### Python and esptool

- esptool 5.7.0 needs Python 3.10 or later and pip. Espressif also publishes binaries that need no Python, for macOS, Windows and Linux. It warns that antivirus software may report them as malware ([installation.rst L12-L60](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/installation.rst?plain=1#L12-L60)).
- The build of those binaries has steps for Windows signing and Apple notarization ([build_esptool.yml L55-L65](https://github.com/espressif/esptool/blob/v5.7.0/.github/workflows/build_esptool.yml#L55-L65)). They are 62 to 79 MB packed ([release](https://github.com/espressif/esptool/releases/tag/v5.7.0)).
- Inference: with that binary as the separate program, only inkswitch's own part would still need Python, or packaging and signing of its own.
- The X4 Pro project with a Python script documents what goes wrong: no `python3` on macOS, and pip refusing to install on Homebrew, Debian and Ubuntu, which then needs a virtual environment ([FLASHING.md L46-L51](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/docs/FLASHING.md?plain=1#L46-L51)).

### A binary of one's own

- **macOS:** since Catalina, downloaded software must be notarized by default. Otherwise the user has to go to System Settings and choose "Open Anyway" ([Apple](https://support.apple.com/en-us/102445)). The developer program costs 99 USD a year ([Apple](https://developer.apple.com/programs/whats-included/)).
- **Windows:** an unsigned file shows "Windows protected your PC", and the user must choose "Run anyway". Its reputation starts from zero with every version. A signed file is also flagged until it has a reputation. Smart App Control on Windows 11 blocks unsigned files without one. Microsoft's signing service starts at 9.99 USD a month ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)).
- espflash publishes one zip of about 8 MB for each system ([release](https://github.com/esp-rs/espflash/releases/tag/v4.7.0)). Its release workflow shows no signing step ([release.yml](https://github.com/esp-rs/espflash/blob/v4.7.0/.github/workflows/release.yml)).

## 3. A 16 MB backup in a browser

**Memory is not the limit, the way of reading is.** 16 MB fits in one buffer. But esptool-js copies everything received so far for each 4 KB packet ([esploader.ts L1500-L1518](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L1500-L1518)). One project worked out about 34 GB of copying for 16 MB in one call, and reads 256 KB at a time into one buffer instead ([backup.ts L27-L31](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/flasher/src/backup.ts#L27-L31)).

**Long reads have failed for real users.**

- On the older CrossPoint flasher, several owners could not finish a full save. Some failed at 100%, some at 26%. Several then succeeded with esptool ([xteink-flasher issue 20](https://github.com/crosspoint-reader/xteink-flasher/issues/20)). Those reports are about the X4, an ESP32-C3.
- On the X4 Pro an owner reported failure at about 34% on 2026-08-03. The issue is still open ([crosspoint-tools issue 28](https://github.com/crosspoint-reader/crosspoint-tools/issues/28)).
- CrossPoint changed its reads after that: pieces ([fcb4648](https://github.com/crosspoint-reader/crosspoint-tools/commit/fcb4648eb5)), watchdogs off ([ddbcd0d](https://github.com/crosspoint-reader/crosspoint-tools/commit/ddbcd0d8bb)) and small packets ([f69609e](https://github.com/crosspoint-reader/crosspoint-tools/commit/f69609e48e)).
- esptool-js 0.8.0, three days old, limits what is in flight because "Chrome drops bytes" otherwise, and checks the stub's MD5 ([L1485-L1550](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L1485-L1550)). Whether that makes CrossPoint's workaround unnecessary is not stated anywhere.

**Time.** CrossPoint's page says about 25 minutes (first note). The other project reports 53 s for a backup on its X4 Pro ([README L36-L37](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/README.md?plain=1#L36-L37)). That was with esptool: its web page had not been run on a reader yet ([L19-L20](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/README.md?plain=1#L19-L20)).

**Saving the file.** Writing straight to a file the user picks needs `showSaveFilePicker`. Chrome and Edge have it, Firefox and Safari do not ([MDN data](https://github.com/mdn/browser-compat-data/blob/7944de4fe6bee415fe9a593b2dc58428181bc292/api/Window.json)). CrossPoint reads into memory and then starts a download ([DebugPage.jsx L616-L631](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/pages/DebugPage.jsx#L616-L631)). Inference: after a plain download the page cannot see whether the file reached the disk. FR-008 would need the user to pick the saved file again, so that the page can check it.

**What existing web flashers do.**

| Page | Full backup |
|---|---|
| CrossPoint | Yes, on its debug page, not a step of the install |
| [PaperPaw](https://paperpaw.org/flash) | Yes, and expected before the first write over other firmware. On some models the user may say they have one ([its script](https://paperpaw.org/static/flash/flash.js), comments at the top). It also refuses a reader with any lock set |
| [ha-paper](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/docs/FLASHING.md?plain=1#L18-L31) | Yes, with MD5 per piece. The user may skip it by saying they have one |
| [esp32tool](https://github.com/Jason2866/esp32tool) | Yes, with retries |
| [ESP Web Tools](https://github.com/esphome/esp-web-tools/blob/3ec96ee4cb71e94e63ee0cfc9a3131e9e1b46c89/src/flash.ts), which WLED's installer uses | No. Its flashing code erases and writes |

## 4. Safety

**FR-012, no eFuse burn.** A burn is a series of register writes. espflash's own function shows it ([target/mod.rs L1867](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/target/mod.rs#L1867)). So a library with a public register write can burn a fuse, whether or not it has a function for it.

| | Function that burns | Register write | What the installer can do |
|---|---|---|---|
| esptool | `espefuse`, installed with it ([setup.py](https://github.com/espressif/esptool/blob/v5.7.0/setup.py)) | `write-mem` ([L606](https://github.com/espressif/esptool/blob/v5.7.0/esptool/cmds.py#L606)) | One function starts esptool, with a fixed list of subcommands. A test checks the list |
| espflash | `Chip::write_efuse`, public | `Connection::write_reg`, public ([L693](https://github.com/esp-rs/espflash/blob/v4.7.0/espflash/src/connection/mod.rs#L693)) | One module owns the connection and offers only read, hash and write. A lint forbids the two calls |
| esptool-js | None | `writeReg` ([L455](https://github.com/espressif/esptool-js/blob/v0.8.0/src/esploader.ts#L455)) | The same, with a lint. The watchdog fix needs `writeReg`, so it must be allowed for those addresses only |

Inference: "the tool has no code path that can" is true of inkswitch's own code in all three. It is not true of the library underneath in any of them. The process boundary of shape A is the narrowest to review, because everything that reaches the reader is a list of arguments.

**A page that changes later.** A hosted page is new code at each visit. What the sources offer:

- Subresource Integrity lets a page fix the exact content of the scripts it loads ([MDN](https://github.com/mdn/content/blob/main/files/en-us/web/security/defenses/subresource_integrity/index.md)). It does not protect the page itself. Inference: whoever controls the site can change both.
- A release can carry the whole page as a zip, with the firmware in it, to run from `localhost`. ha-paper does this ([README L55-L61](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/README.md?plain=1#L55-L61)). It gives a fixed version, but needs a local web server.
- That page also checks its files against checksums, and one module decides every write and refuses the rest ([writePlan.ts](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/flasher/src/writePlan.ts)).
- CrossPoint keeps its copy of esptool-js in its repository instead of loading it from elsewhere ([esptool.bundle.js](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/esptool.bundle.js)).

A downloaded binary or script stays what it was. An esptool installed with pip changes when the user updates it, so shape A has to check the version it finds.

## 5. Upkeep and licence

Commits are from 2025-12-27 to 2026-12-27, without bots, from the GitHub API.

| | Licence | Releases in that year | Commits | Authors | Share of the busiest author |
|---|---|---|---|---|---|
| esptool | GPL-2.0-or-later | 7 of 5.x, and 4.x beside it | 319 | 25 | 22% |
| espflash | MIT or Apache-2.0 | 4 | 123 | 29 | 49% |
| esptool-js | Apache-2.0 | 6 | 38 | 9 | 74% |
| ESP Web Tools | Apache-2.0 | not counted | 52 | 10 | 40% |
| WebSerial ESPTool | MIT | not counted | 221 | 4 | 99% |

**GPL.** The FSF says that pipes, sockets and command-line arguments are normally used between separate programs. It adds that an exchange that is intimate enough could still make them one ([GPL FAQ](https://www.gnu.org/licenses/gpl-faq.html)). That describes shape A. It is the FSF's view and not a ruling. Shipping esptool's binary in inkswitch's own download would add the GPL's duties for that binary. The licences of espflash and esptool-js do not raise this question for an MIT project.

**What each costs to keep working.**

- **A:** follow esptool's options and output. A process per step means reading text, or files, rather than values.
- **B:** follow a library whose main branch has changes to public functions waiting. Build and sign for each system.
- **C:** carry workarounds until esptool-js has them, and test in at least two browser families. Hosting is static files.
- **D:** write and maintain the browser transport (below).
- **E:** two implementations of the same steps.

**Shape D in detail.** espflash's image and command code builds without a serial port, and its changes on main mention WebAssembly callers ([changelog on main L19](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/CHANGELOG.md?plain=1#L19)). The parts an installer needs do not:

- `Flasher` and `connection` exist only with the `serialport` feature ([lib.rs L35-L37](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/espflash/src/lib.rs#L35-L37)).
- The port is a fixed type, a Unix terminal or a Windows COM port, and not something a caller can replace ([connection/mod.rs L53-L58](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/espflash/src/connection/mod.rs#L53-L58)). The code also waits by blocking, which a page's main thread does not allow (inference).
- Its CI checks no WebAssembly target ([ci.yml](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/.github/workflows/ci.yml)).
- No crate named `esp-web-flash`, `esptool-rs`, `espflash-wasm` or `web-serial` exists on crates.io. The one repository found, [espflash-wasm](https://github.com/georgik/espflash-wasm), calls itself experimental and was last changed in September 2023.

## 6. Tests without a reader

- **A:** the steps can be tested with a stand-in for esptool. ha-paper does a backup, flash and restore round trip that way ([test_x4flash.py L55-L185](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/firmware/tools/test_x4flash.py#L55-L185)). The real esptool can also talk to Espressif's QEMU over a socket (first note). It then cannot apply what is special to USB-Serial/JTAG ([remote-serial-ports.rst L14-L15](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/remote-serial-ports.rst?plain=1#L14-L15)).
- **B:** espflash tests its own fuse code against a ROM loader emulated on a pseudo-terminal, on Unix only ([target/mod.rs on main, L2503-L2615](https://github.com/esp-rs/espflash/blob/542b54c248cc1c9d96b3accb7503fa53eb033c00/espflash/src/target/mod.rs#L2503-L2615)). An installer can do the same, because `Connection::new` takes the port. Whether espflash can use QEMU's socket was not found. Its fixed port type suggests not directly.
- **C:** ha-paper runs the real esptool-js against a fake chip that erases, writes and hashes a 16 MB array. So its tests see the addresses that are really sent ([fakeChip.ts L48-L60](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/flasher/test/fakeChip.ts#L48-L60)). They cover a wrong piece in a backup, other chips and unsafe layouts ([flow.test.ts](https://github.com/daangeijs/ha-paper/blob/f1531b7019b38443250e9780f061140754a451e1/flasher/test/flow.test.ts)). CrossPoint tests lost and damaged packets ([flasher.test.mjs L151-L239](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/lib/flasher.test.mjs#L151-L239)).
- **E:** the same images, tables, fuse words and expected refusals can be plain files that both sides read. This is an inference. ha-paper keeps its offsets by hand in both places.

No emulator covers the real USB port, so lost bytes, resets and long reads need a reader in every shape.

## 7. What these users already use

| Project | Way it names |
|---|---|
| [CrossPoint](https://github.com/crosspoint-reader/crosspoint-reader/blob/82bb8a3cb7d0d711afc2a3d360c9c61e00d95171/README.md?plain=1#L91-L132) | Web installer, "recommended". Then esptool with pip |
| [CrossInk](https://github.com/uxjulia/CrossInk) | Its own web page, "the fastest way". Then the command line |
| [YACP](https://github.com/Sichroteph/YACP) | CrossPoint's page with a custom file |
| [CrossPoint CJK](https://github.com/CrossPoint-CJK/crosspoint-reader-cjk) | Its own web page |
| [PaperPaw](https://github.com/hthoene/paperpaw) | Its own web page with a backup. espflash for developers |
| [TernOS](https://github.com/azw413/TernOS) | Its own web page. espflash for developers |
| [ha-paper](https://github.com/daangeijs/ha-paper) | Web page, or a Python script with esptool |
| [PapyriX](https://github.com/bigbag/papyrix-reader) | Its own command-line tool in Go, one file per system |
| [Pocket X Writer](https://github.com/webmatze/pocket-x-writer) | esptool in a virtual environment |

Seven of these nine offer a web page. No project was found that asks owners to install espflash. CrossPoint's users do also install a desktop program for locked readers, offered as `.dmg`, `.msi` and `.deb` ([UnlockerPage.jsx](https://github.com/crosspoint-reader/crosspoint-tools/blob/11073cb2cae45f564559f95ff4302a6e1fe57625/src/pages/UnlockerPage.jsx)).

### Comparable projects outside this group

- **Meshtastic** had a Python program with a window.
  - Its single-file version was deprecated on 2022-03-10 ([README](https://github.com/meshtastic/Meshtastic-gui-installer/blob/f87e26de5243149a8e65289ca0aa225f2db67cb8/README.md)). In the same days Windows Defender reported it as a trojan, which Microsoft then cleared ([issue 141](https://github.com/meshtastic/Meshtastic-gui-installer/issues/141)).
  - In November 2022 the documentation recommended the web installer "due to its ease of use", above all for newcomers ([PR 527](https://github.com/meshtastic/meshtastic/pull/527)). In 2023 the Python program was dropped as "no longer supported" ([PR 692](https://github.com/meshtastic/meshtastic/pull/692)).
  - No announcement was found that gives the reason for the move itself. That the virus warning was part of it is not stated.
- **ESPHome** retired its desktop flasher "in favour of browser based flashing" ([README](https://github.com/esphome/esphome-flasher)). It does not say why.
- **Tasmota** and **WLED** point new users to a web installer ([Tasmota](https://github.com/tasmota/install), [WLED](https://github.com/wled/WLED-WebInstaller/blob/e18a58cfa333f90e01d85aab9935c0946a38c432/README.md)).
- **Adafruit** kept its page and moved it from its own protocol code to esptool-js in December 2024, once that had become stable enough ([README](https://github.com/adafruit/Adafruit_WebSerial_ESPTool)).
- **esp32tool** builds a page, an Electron app and a command line without Node.js from one TypeScript code base ([README](https://github.com/Jason2866/esp32tool/blob/5ccf37349b5ac8720b529ca52bb5198c9a49b46e/README.md)). It does in TypeScript what shape D would do in Rust.
- **qFlipper** is a Qt desktop program with a command line, for three systems ([README](https://github.com/flipperdevices/qFlipper)). It has a backup of settings. Its last release is from November 2023.

## What the facts favour

Three shapes stand out. This is a statement of trade-offs and not a decision.

1. **A web page on esptool-js (C).** It reaches the most owners with the least to install, and it is what they know. Against it: the backup is the weakest part, on record with real users, and it needs workarounds that inkswitch would carry. The brownout fix is missing in the current release. Safari users need another browser.
2. **Python with esptool as a separate program (A).** It has every fix today, the fastest backup reported on this reader, and the smallest surface to review for FR-012. Against it: Python and pip are a real hurdle for owners who are not developers.
3. **Both, with a shared contract and shared test data (E).** The command line serves the proofs and the people who test builds. The page serves owners. It removes the choice between reach and reliability, and costs a second implementation to keep safe. One MIT project shows it for this reader, though its page was not yet proven on hardware.

Rust on espflash (B) takes the place of A in the second and third if one file without Python matters more than having the fixes in a release today. It depends on a release after 4.7.0, or on pinning a commit, and on paying for and running code signing. Shape D would remove the second implementation, but its missing part, the browser transport, is the part that the reports above show to be hard.

## Unverified

- **A full read in a browser on the X4 Pro with esptool-js 0.8.0**, with or without CrossPoint's workaround. No report was found.
- **A 16 MB read in Firefox.** The one report is about flashing. How Firefox's buffering behaves with this port is not known.
- **WebSerial with this reader on Android**, and which devices offer wired ports.
- **Whether CrossPoint's 25 minutes still hold** after its latest changes.
- **Whether Power must be held** during a transfer on the X4 Pro. Projects disagree.
- **Whether espflash 4.7.0 resets in a long read** because of the watchdogs. It follows from the code. No report for this reader was found.
- **Whether a page in a background tab, or a sleeping computer, breaks a long read.** Not looked into.
- **When the next espflash release comes.** No date was found.
- **Whether esptool's macOS and Windows binaries open without a warning.** The build has signing steps. The files were not downloaded.
- **Why Meshtastic and ESPHome moved to the web**, beyond the words quoted.
- **How the GPL applies to a download that includes esptool's binary.** That needs somebody who can give legal advice.
- **The search for a WebSerial transport for espflash** covered crates.io by name and GitHub by search. A project under another name could have been missed.

## Sources

- esptool [v5.7.0](https://github.com/espressif/esptool/tree/v5.7.0), espflash [v4.7.0](https://github.com/esp-rs/espflash/tree/v4.7.0) and [main at 542b54c](https://github.com/esp-rs/espflash/tree/542b54c248cc1c9d96b3accb7503fa53eb033c00), esptool-js [v0.8.0](https://github.com/espressif/esptool-js/tree/v0.8.0)
- [esp-flasher-stub](https://github.com/espressif/esp-flasher-stub) and [esp-stub-lib](https://github.com/espressif/esp-stub-lib)
- CrossPoint: [crosspoint-tools at 11073cb](https://github.com/crosspoint-reader/crosspoint-tools/tree/11073cb2cae45f564559f95ff4302a6e1fe57625), [crosspoint-reader](https://github.com/crosspoint-reader/crosspoint-reader), [xteink-flasher](https://github.com/crosspoint-reader/xteink-flasher)
- Other reader projects: [ha-paper at f1531b7](https://github.com/daangeijs/ha-paper/tree/f1531b7019b38443250e9780f061140754a451e1), [PaperPaw](https://github.com/hthoene/paperpaw), [papyrix-flasher](https://github.com/bigbag/papyrix-flasher), and those in section 7
- Browsers: [MDN compatibility data at 7944de4](https://github.com/mdn/browser-compat-data/tree/7944de4fe6bee415fe9a593b2dc58428181bc292), [Mozilla on Web Serial](https://hacks.mozilla.org/2026/05/web-serial-support-in-firefox/), [Chromium on Android](https://groups.google.com/a/chromium.org/g/blink-dev/c/HBJ-uYFvkpM), [WebKit's position](https://github.com/WebKit/standards-positions/issues/199)
- Systems: [Apple on opening apps](https://support.apple.com/en-us/102445), [Apple Developer Program](https://developer.apple.com/programs/whats-included/), [Microsoft on SmartScreen](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation), [Microsoft on the USB serial driver](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/usb-driver-installation-based-on-compatible-ids)
- [GNU GPL FAQ](https://www.gnu.org/licenses/gpl-faq.html)
- Comparable tools: [Meshtastic's Python flasher](https://github.com/meshtastic/Meshtastic-gui-installer) and [web flasher](https://github.com/meshtastic/web-flasher), [ESP Web Tools](https://github.com/esphome/esp-web-tools), [esphome-flasher](https://github.com/esphome/esphome-flasher), [WebSerial ESPTool](https://github.com/Jason2866/WebSerial_ESPTool), [esp32tool](https://github.com/Jason2866/esp32tool), [Adafruit](https://github.com/adafruit/Adafruit_WebSerial_ESPTool), [WLED](https://github.com/wled/WLED-WebInstaller), [Tasmota](https://github.com/tasmota/install), [qFlipper](https://github.com/flipperdevices/qFlipper)
