# Contract: the installer's commands

Every command names the port or finds the one reader connected. Every command that writes needs `--backup <file>` to exist and to pass `check`, shows what it will write, and waits for a typed yes. `--yes` gives that yes in a script. Exit 0 on success, 1 on a failure, 2 on a refusal. A refusal writes nothing.

| Command | Does | Refuses when |
|---|---|---|
| `inkswitch backup <file>` | Reads the whole flash in pieces, compares its hash with the chip's MD5, writes the file and its description | The read or the comparison fails |
| `inkswitch check [--backup <file>]` | Reads chip, security state, table and both slots. Says which profile fits, what is in each slot, and whether inkswitch is installed and whole. Never reads nvs, where a firmware keeps networks. The screen stands still for about a minute, and the reader restarts at the end, also after a failure: the command says so first. With a backup: whether the file still matches its description | Never writes. Exits with 2 when it finds a reason for which `install` would refuse, and names every one |
| `inkswitch install` | Writes the bootloader, the table, the menu app and an empty record. Moves nothing else | No checked backup. Unknown profile. Security state not readable, or anything in it set. The second slot's image would be cut by the smaller slot |
| `inkswitch add <image> [--slot N]` | Writes a released image into the slot that is not chosen, and its copy to the card's folder if the card is reachable | The image is not for this chip, or too large. It would write the chosen slot without `--slot` |
| `inkswitch restore <file>` | Writes the backup back, with flash mode, frequency and size kept as they are in the file, then compares | The file fails its check, or is from another reader, unless `--other-reader` |
| `inkswitch remove --keep N` | Writes the model's shipped bootloader and table from the backup's own copy, with the kept firmware in the first slot | The backup holds no shipped bootloader |

No command burns an eFuse, and the tool has no code path that can.
