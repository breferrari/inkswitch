# Data model: Web installer

## Model (`profiles/models.toml`)

| Field | Meaning |
|---|---|
| `brand`, `name` | As the owner reads them, plain text. A brand may have a logo, with where it came from and what allows its use |
| `profile` | The folder in `profiles/`, or none: then it is not supported yet |
| `why_not` | For one without a profile: what is missing, in a sentence |
| `mixed_up_with` | Each other model that can pass the same checks, with the question that tells them apart, and what the page can read that settles it, if anything |
| `never` | For one whose boot region must not be written: the reason. A profile for it is refused by the test |

A model with `profile` has to name one that exists. A test holds both files together.

## Known firmware (`profiles/releases.toml`)

| Field | Meaning |
|---|---|
| `name` | What the menu will call it, 1 to 32 plain characters |
| `project` | The address of the project |
| `list` | A GitHub repository whose releases the page may read, or none |
| `channel` | release or nightly |
| `files` | For each model: a pattern for the file's name, or a fixed link. The page also uses it to see that a slot holds a release for another model |
| `needs` | What it wants beyond a slot, such as partitions of its own |
| `package` | Whether the file is a full package, from which only the app is taken |
| `update` | What its own update does to the other slot, or "not known" |
| `seen` | Version, model, SHA-256 of the file, that of the app alone where the file is a full package, on a reader or in the emulator, date, the document that has it, and whether it slept and woke, or that nobody tried. Any number of them. The page tells apart: this very file was seen, another one of this version was, or none |
| `not_seen_to_work` | Versions that were tried and did not, with the way there is |

The name also picks the rule for its version in `profiles/firmwares.txt`.

## Choice for a slot

`keep`, or `new` with a name and a file. The file is a known firmware, one out of a backup, or any other. A name is different from that of the other slot.

- A file is one app image, a full package, or a backup of a reader.
- Known by: the project's checksum, else the SHA-256 in `seen`, else nothing. The page says which.

## Work

What the rules hold from the yes to the end: the kind, the backup, the list of writes, and where it is.

```text
planned -> agreed (the yes) -> at write n of m -> done
                                      |-> stopped: nothing written | starts X (seen to start on this reader, or not) | needs USB
```

"Needs USB" is only possible at the loader and the table. After a cut the kept list takes the place of `planned`, and the work begins at the write that was cut.

The kept list of a set-up is one file of bytes in the browser's own folder, made and read by the rules alone: a number of its format, the reader's address, the places that it compares with what they held before, each write with its bytes, and a SHA-256 of it all. No place with settings is among them. Beside it the page keeps the description of the backup that belongs to it, and the names and versions for the drawn menu. The work ends it: done, undone, or nothing written.

## Backup

As in the first feature: the flash and `<file>.toml`. `compared_with_chip_by_esptool` holds the name and version of what compared it, also from the page. The page makes a lost description again only if the file equals the connected reader.
