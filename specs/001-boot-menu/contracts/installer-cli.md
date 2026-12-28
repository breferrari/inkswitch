# Contract: the installer's commands

Every command names the port or finds the one reader connected. Every command that writes needs `--backup <file>` to exist and to pass `check`, shows what it will write, and waits for a typed yes. `--yes` gives that yes in a script. Exit 0 on success, 1 on a failure, 2 on a refusal. A refusal writes nothing.

| Command | Does | Refuses when |
|---|---|---|
| `inkswitch backup <file>` | Reads the whole flash in one go, compares it with the chip's MD5, and writes the file and its description, `<file>.toml`. Both are for their owner only, where the system has such rights. The file has its name only once it was compared: until then it is `<file>.unchecked`, and is removed on a failure. The reader restarts at the end | The read or the comparison fails: then there is no file. One of the names is taken. (On a disk without hard links, such as many cards and USB sticks, a file that appears in the very last moment would still be replaced.) A reader that `install` would refuse can still be backed up, if its flash can be read |
| `inkswitch check [--backup <file>]` | Reads chip, security state, table and both slots. Says which profile fits, what is in each slot, and whether inkswitch is installed and whole. Never reads nvs, where a firmware keeps networks. The screen stands still for about a minute, and the reader restarts at the end, also after a failure: the command says so first. With a backup, and without a reader: whether the file is the one that its description describes, and what is in it. That finds a damaged or a wrong file. It does not prove who made either | Never writes. Exits with 2 when it finds a reason for which `install` would refuse, and names every one |
| `inkswitch install` | Writes the bootloader, the table, the menu app and an empty record. Moves nothing else | No checked backup. Unknown profile. Security state not readable, or anything in it set. The second slot's image would be cut by the smaller slot |
| `inkswitch add <image> [--slot N]` | Writes a released image into the slot that is not chosen, and its copy to the card's folder if the card is reachable | The image is not for this chip, or too large. It would write the chosen slot without `--slot` |
| `inkswitch restore <file>` | Writes the backup back, with flash mode, frequency and size kept as they are in the file, then compares | The file fails its check, or is from another reader, unless `--other-reader` |
| `inkswitch remove --keep N` | Writes the model's shipped bootloader and table from the backup's own copy, with the kept firmware in the first slot | The backup holds no shipped bootloader |

A program named with `--esptool <file>` is the one that talks to the reader: whoever names it vouches for it. A reader that was put into download mode with its buttons may need its reset button at the end of a command.

No command burns an eFuse, and the tool has no code path that can.
