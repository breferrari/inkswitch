// The lists of the set-ups that were begun, each kept before its first write, so that a page opened anew can go on. One goes once its set-up is done
// or undone. What is in a list only the rules know.
import { bytesOf, each, put, remove } from "./storage.js";

const LIST = "list.bin", ABOUT = "about.json";
const PLACE = "begun";

/** `about` is plain data: the `description` of the backup from before, and the `rows` of the menu at the end. Gives its id, or throws a `NotKept`. */
export const keepList = (list, about) => put(PLACE, [[LIST, list], [ABOUT, JSON.stringify(about)]]);

/** What is said of each, with its id. */
export const begun = () => each(PLACE, ABOUT, async (id, text) => ({ ...JSON.parse(await text(ABOUT)), id }));

export const listOf = (id) => bytesOf(PLACE, id, LIST);

export const forgetList = (id) => remove(PLACE, id);
