# Contract: `inkswitch setup`

`inkswitch setup --backup <new file> --build <folder> --first <keep or file> --second <keep or file> [--first-name <name>] [--second-name <name>] [--start <1 or 2>]`

- Sets up both slots with one backup and one typed yes, on a reader with or without inkswitch.
- Makes the backup itself, as `add` does. A second run with the same file goes on after a cut.
- Says before the yes what is in each slot afterwards, which firmware goes and is then only in the backup, and where a cut needs USB.
- `<file>` is an app image or a full package.
- Refuses what the list refuses, and what `install` and `add` refuse. But a reader without a whole firmware is refused only if no new one is given.
- On a reader without inkswitch it saves the originals, as `install` does.
- Only in a build with `untried`, until it was tried on a reader.
- `install` and `add` stay as they are.
