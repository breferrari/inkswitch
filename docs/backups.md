# What a backup holds, and where it goes

`inkswitch backup` copies the reader's whole flash into one file, compares it with the chip, and writes nothing to the reader. `check --backup` looks at such a file again later.

**Keep it private.** It holds what the reader holds, saved Wi-Fi passwords included. The card is not in it.

- The file is made for your account only, and `backup` says so if the disk does not keep that. Access lists and the folder's own rights are yours to look at. A cloud service that copies the folder copies the backup too.
- While something is written to a reader, pieces of firmware lie beside the backup, in a folder with its name and `.pieces` that only you can open. A firmware that you built yourself can have a password in it. The folder is removed at the end. If inkswitch was killed, the next run with the same backup removes it, or you do.
- Your temporary folder only gets what says what is on the reader: the loader, the table, and the names and versions of the firmwares.
