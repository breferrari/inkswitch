#include "words.h"

#include <stdio.h>

// A line has room for 35 letters. The names are cut so that what is said about them is always there.

void words_for(isw_why_t why, const isw_seen_t *seen, const slot_text_t text[2], char message[WORDS_ROOM])
{
    message[0] = 0;
    switch (why) {
    case ISW_WHY_NOTHING:
        break;
    case ISW_WHY_EMPTY:
        printf("menu: nothing to start\n");
        snprintf(message, WORDS_ROOM, "There is no firmware to start.");
        break;
    case ISW_WHY_NONE_CHOSEN:
        printf("menu: nothing is chosen\n");
        snprintf(message, WORDS_ROOM, "Choose what to start.");
        break;
    case ISW_WHY_CRASHES:
        printf("menu: %s keeps crashing\n", slots_label(seen->last));
        snprintf(message, WORDS_ROOM, "%.18s keeps crashing.", text[seen->last].name);
        break;
    case ISW_WHY_NO_START:
        printf("menu: %s does not start\n", slots_label(seen->last));
        snprintf(message, WORDS_ROOM, "%.18s does not start.", text[seen->last].name);
        break;
    case ISW_WHY_UPDATE:
        printf("menu: the update in %s is not confirmed\n", slots_label(seen->unconfirmed));
        snprintf(message, WORDS_ROOM, "An update did not say it works.\nChoose what to start.");
        break;
    case ISW_WHY_UPDATE_INSTEAD:
        printf("menu: the update in %s is not confirmed, %s starts\n", slots_label(seen->unconfirmed),
               slots_label(seen->last));
        snprintf(message, WORDS_ROOM, "An update did not say it works.\n%.18s starts instead.", text[seen->last].name);
        break;
    case ISW_WHY_UNDONE:
        printf("menu: an update was undone, %s starts\n", slots_label(seen->last));
        snprintf(message, WORDS_ROOM, "An update was undone.\n%.18s starts again.", text[seen->last].name);
        break;
    case ISW_WHY_WENT_BACK:
        printf("menu: a firmware went back, %s starts\n", slots_label(seen->last));
        snprintf(message, WORDS_ROOM, "The firmware went back by itself.\n%.18s starts again.", text[seen->last].name);
        break;
    case ISW_WHY_DISPLACED:
        printf("menu: \"%s\" was overwritten\n", slots_displaced());
        snprintf(message, WORDS_ROOM, "%.18s was overwritten.", slots_displaced());
        break;
    }
}

void words_for_missing(const char *file, bool unfit, char message[WORDS_ROOM])
{
    printf("menu: its file is %s: \"%s\"\n", unfit ? "no firmware for this slot" : "not on the card", file);
    int length = snprintf(message, WORDS_ROOM, "%.18s was overwritten.\n", slots_displaced());
    if (!file[0]) {
        snprintf(message + length, (size_t)(WORDS_ROOM - length), "To put it back, run inkswitch add\non a computer.");
        return;
    }
    snprintf(message + length, (size_t)(WORDS_ROOM - length),
             unfit ? "On the card, in inkswitch, this is\nno firmware for this reader:\n%s"
                   : "To put it back: inkswitch add on a\ncomputer, or copy it to the folder\ninkswitch on the card, as\n%s", file);
}
