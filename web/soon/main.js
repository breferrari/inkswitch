// Draws the reader of the first page. The rows of its menu stand in the page, from profiles/.
import { drawReader } from "../page/drawn-reader.js";

const place = document.getElementById("reader");
drawReader(place, JSON.parse(place.dataset.rows));
