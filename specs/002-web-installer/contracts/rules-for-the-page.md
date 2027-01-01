# Contract: the rules for the page

`installer/web` gives the page these objects. It adds no rule. Texts for the owner come from the rules where they are a refusal or a state, and from the page where they lead through it.

| Object | Gives |
|---|---|
| `models()`, `releases()` | The data of `profiles/`, read and checked |
| `Check` | The next question to the chip, and at the end the report: model, locks, table, slots, inkswitch, refusals. Of the slots also why nothing can be chosen now, why a firmware in one cannot be kept, and whether one that holds nothing has traces of a write that was cut. Also the refusal of a reader that holds a firmware made for another model, by a mark in it, and with `Lists` by its checksum. The backup stays open then. From a file of the owner a `File`, and it refuses one that is too long by its length, before it is read. Of a backup that was made after it, whether that holds what the report showed. Of a set-up, whether both slots get the read-only mark, and of a firmware in a slot, whether it may not keep to it |
| `Backup` | From a file and its description: whole or why not, whether it equals the reader, what is in it. Its description as text for a new one: for that it asks the chip for the two words of the reader's address. Beside it only `Owner` and `Work` ask for them, and the page never shows them |
| `Owner` | From the address that it asks the connected reader for, and the description of a backup: whether that backup is from another reader. It never gives the address out |
| `Lists` | From the releases that the page got: which file a slot holds, if it was made for another model, which lists did not come, and the current version of a firmware, the one before it, and a nightly where the project has one. Each has its version, size and address where the project's list gives them. Also the page of a project, whose file one is by its checksum, what the list says of a file, and whether a file calls itself another known firmware |
| `File` | From a picked file: what it is, version, length, hash, whether it was taken out of a full package, whether it fits a slot and why not. Also refused is a version that was not seen to work, and a firmware with the mark of another model. Each refusal is one of five kinds, for which the page has the words: `damaged`, `model`, `long`, `version`, `none`. Also whether the firmware may not keep to the read-only mark |
| `names()`, `name_fault()` | A name for each firmware that the reader will have, with what tells two of the same name apart. And what stands against two names: `same`, `long`, or the first sign that the menu cannot show |
| `Plan` | From a report and the choices: the flash as it is and as it will be, what goes, what is not known, or the refusal. For set-up, restore and update. Of a set-up also its list as bytes, for the page to keep before the first write: the writes, what they compare, what was there before, the reader's address, a number of the format, and a checksum. It has no settings of a firmware in it. `Check` makes a `Plan` from it again, or gives nothing if it is damaged, of another format, or of another reader. A choice is a `File`, or a release by its version, size and checksum in the project's list. A restore also takes its `Backup` |
| `Work` | From a plan and the yes, a `File` for each release in it that has the checksum of the plan, and a `Backup` that equals the reader or the word that the owner skipped it: the lead. After a cut, a list that was kept takes the place of all of these, for a click as its yes and on the reader that it was made for. No other way gives a write. A `File` that does not fit the plan is a refusal |

`Work.next(answer)` gives one of:

| Asks | The page answers with |
|---|---|
| `compare`, offset, bytes | whether the chip's MD5 of that range is that of the bytes |
| `read`, offset, length | the bytes |
| `word`, address | the four bytes. Only for the reader's address |
| `ready` | nothing. The reader is the one that the work was begun for, and what follows writes |
| `write`, offset, a source and a range in it, a name for the owner, how often to try a piece again | done, once the chip's own sum of the whole range was right, or the error. It erases the range first, and the range is whole sectors |
| `stopped`, the state of the reader, what to do | nothing |
| `found`, whether the reader is as before the list or as a cut leaves it | nothing. Only for `Plan.look()`, which takes a kept list, looks, and writes nothing |
| `done` | nothing |

Before the first `write`, `Work` compares the reader's address with that of the backup, and stops if it is another. Without a backup it takes the address that it read when the work began. In both cases the browser keeps it with the list until the work is done or undone. Where it kept no list, or no longer has the backup, only the open page can go on. It is kept so that after a cut the work goes on only on the same reader. Then `Work` first reads from the reader how far the list came, and stops without a write if the reader is not as a cut in it leaves it. A `write` carries no bytes: the page takes them from the source that it names.

Before the first `write`, `Work.ranges()` gives all ranges of the list. The guard is opened with them once.

`Work` does not restart the reader. The page does, after `done`, and after `stopped` where the rules say that it is safe.

A build without `untried` gives no `Work` for what was not tried on a reader, and `Plan` says so.
