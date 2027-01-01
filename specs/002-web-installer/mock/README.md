# The agreed mock of the page

The maintainer settled this mock on 2026-12-31. The page is built to match it: each screen, each text, each control, and the order of the steps.

**A deviation needs a yes before it is built,** from the maintainer or from whoever they name for it. This holds for anything added, left out, reworded or moved, also when a review, the spec or a limit of the browser asks for it. Show the difference beside the mock and ask. The change then goes into the mock first, in the same pull request, and the text of that pull request names it.

Where the mock and another document differ in what an owner sees or does, the mock holds, and the document is corrected.

Run it, from the root of the repository:

```sh
node web/serve.mjs specs/002-web-installer/mock 8128
```

In "Everything that changes", "The boot menu" is there only for a reader that has none, and the sentence about the read-only mark only where both slots get it: one firmware in two versions does not while nothing but a name changes. The line about a firmware's own update, which `Something is wrong` shows, is there and in the box of that firmware, only for one that may not keep to the mark.

It opens no serial port and writes to no reader. The dashed strip at the top belongs to the mock, not to the page: it chooses which reader to pretend, `Something is wrong` shows each case that the page has to say, and `Pull the cable` shows what a cut looks like. The versions are those of the day it was made, and `files/rules/` is `installer/web` as built from commit 7452083: leave it as it is. What binds is what an owner sees and does, not what that copy of the rules decides. The mock may name models and firmwares, which the page may not (principle V). The files to download under "About this version" are not in it.
