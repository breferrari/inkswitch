# What two firmwares do to each other's settings

inkswitch gives each firmware a slot of its own. The settings in the flash and the card stay shared, and most of what a firmware keeps is on the card. This page says what that means for an owner.

It is about **CrossPoint 2.1.0 and CrossInk 2.1.0** on the Xteink X4 Pro. CrossInk comes from CrossPoint and uses the same folder, `/.crosspoint`. Another version may differ. How it was found is in [the proof](proofs/two-firmwares-one-card.md).

## What to do

- **Put the reader to sleep before you press Reset.** CrossInk saves the page only after ten pages, after five minutes, or when you leave the book or put the reader to sleep. A reset from an open book can lose the last pages.
- **Enter passwords again in CrossPoint after CrossInk has used them.** That is for Wi-Fi, OPDS servers and KOReader sync. CrossInk goes on working.
- **Set these once in CrossInk:** Settings > Controls > Home Button, and the UTC offset of its clock.
- **Find your page yourself after a switch.** Each firmware remembers its own.

## What is shared

| What | What happens |
|---|---|
| Books, fonts and sleep pictures on the card | Both look in the same folders. Nothing is lost by a switch |
| **Passwords:** Wi-Fi, OPDS servers, KOReader sync | **CrossPoint can no longer use them once CrossInk has read them.** CrossInk writes them back in a form of its own. CrossPoint takes that for the password itself, which is then wrong. Typed again in CrossPoint, they work in both until CrossInk reads them the next time |
| **Page of a book** (EPUB) | Each keeps its own. When CrossInk opens a book for the first time, it begins at CrossPoint's page. After that neither follows the other |
| Settings | CrossInk copies those of CrossPoint once, at a start when it has none of its own. After that each has its own. Two do not fit: the Home button then does nothing in CrossInk, and its clock shows UTC |
| Which book is open, the list of recent books | One list for both. When CrossPoint saves it, what CrossInk alone keeps there is gone, such as a favourite sleep picture. CrossInk then shows its "What's New" again |
| Bookmarks and clippings | The same folders. Whether each shows those of the other was not looked at |
| List of the library | One file. CrossPoint does not read the one that CrossInk made, and makes its own again |
| Prepared pages of a book | Each has its own, so a book is prepared twice |
| "Clear cache" | Removes the prepared pages of both, whichever firmware does it. Your page in a book may go too, in both |

## With HA Paper

HA Paper 0.3.1 beside one of the two shares nothing with it that either would miss. It does not use the card, and its entries in nvs are its own. Its factory reset erases those alone.

Under inkswitch it does not keep all of its own, though. It wants a partition called `userdata` for its screens and settings, and one for its web console. inkswitch's table has neither, so it goes on without them, with what it was made with. Its Wi-Fi and its connection to Home Assistant are in nvs and stay.

## In the flash

Neither firmware formats or erases what the other one keeps there. They use the same few entries in nvs, with the same meaning. CrossInk has some of its own. Only CrossPoint has Bluetooth, so no pairing of one can trouble the other. Both can keep fonts or languages in a data partition, and the one of this reader is too small or has another name for that, so neither writes to it.
