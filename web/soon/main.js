// Draws the reader of the first page. Its shape and the rows of its menu stand in the page, from profiles/.
import { DrawnReader } from "../page/drawn-reader.js";

const place = document.getElementById("reader");
new DrawnReader(place).menu(JSON.parse(place.dataset.shape), JSON.parse(place.dataset.rows));
