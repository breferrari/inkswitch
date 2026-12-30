# Contract: the rules for the page

`installer/web` gives the page these objects. It adds no rule. Texts for the owner come from the rules where they are a refusal or a state, and from the page where they lead through it.

| Object | Gives |
|---|---|
| `models()`, `releases()` | The data of `profiles/`, read and checked |
| `Check` | The next question to the chip, and at the end the report: model, locks, table, slots, inkswitch, refusals. With `Lists`, also the refusal of a reader that holds a firmware made for another model. |
| `Backup` | From a file and its description: whole or why not, whether it equals the reader, what is in it. Its description as text for a new one: for that it asks the chip for the two words of the reader's address. Beside it only `Work` reads them, and the page never shows them |
| `Lists` | From the releases that the page got: which file a slot holds, if it was made for another model |
| `File` | From a picked file: what it is, version, length, hash, whether it fits a slot and why not |
| `Plan` | From a report, a backup and the choices: the flash as it is and as it will be, what goes, what is not known, or the refusal. For set-up, restore and update |
| `Work` | From a plan and the typed yes: the lead. No other way gives a write |

`Work.next(answer)` gives one of:

| Asks | The page answers with |
|---|---|
| `compare`, offset, bytes | whether the chip's MD5 of that range is that of the bytes |
| `read`, offset, length | the bytes |
| `word`, address | the four bytes. Only for the reader's address |
| `ready` | nothing. The address is that of the backup, and what follows writes |
| `write`, offset, a source and a range in it, a name for the owner, how often to try a piece again | done, once the chip's own sum of the whole range was right, or the error. It erases the range first, and the range is whole sectors |
| `stopped`, the state of the reader, what to do | nothing |
| `done` | nothing |

Before the first `write`, `Work` compares the reader's address with that of the backup, and stops if it is another. A `write` carries no bytes: the page takes them from the source that it names.

Before the first `write`, `Work.ranges()` gives all ranges of the list. The guard is opened with them once.

`Work` does not restart the reader. The page does, after `done`, and after `stopped` where the rules say that it is safe.

A build without `untried` gives no `Work` for what was not tried on a reader, and `Plan` says so.
