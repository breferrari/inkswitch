# Quickstart: trying the boot chooser

For somebody checking a build, not the user's guide.

1. Connect the reader. `inkswitch check` names the profile and what is in each slot.
2. `inkswitch backup x4pro.bin`, then `inkswitch check --backup x4pro.bin`.
3. `inkswitch install --backup x4pro.bin`. The reader starts the firmware it had.
4. `inkswitch add other.bin --backup x4pro.bin`.
5. Start the reader with the chooser gesture. Both are listed. Choose the other one. Start again without the gesture: it comes back.
6. Update one firmware by its own means. Start. The chooser opens and names what was displaced. Put it back from the card.
7. `inkswitch restore x4pro.bin`. `inkswitch backup after.bin`. The two files are equal.
