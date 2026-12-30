// Serves the page that writes to an emulated chip to this computer alone, after `npm ci --ignore-scripts` in that folder:
//     node tests/browser/serve_write.mjs --emulated-chip [port]
// It is apart from the page that reads, and does not start without that word. A flash without the mark of the test is refused by the page in any case.
import { serve } from "./server.mjs";

const [word, port] = process.argv.slice(2);
if (word !== "--emulated-chip") { console.error("This page writes to a flash. It is for an emulated chip and never for a reader: say --emulated-chip."); process.exit(2); }
serve(["write.html", "read.css", "write_page.js", "writer.js", "gate.js", "wanted.js", "reader/reader.js", "reader/guard.js", "reader/gate.js", "reader/writer.js", "node_modules/esptool-js/bundle.js", "node_modules/esptool-js/lib/md5.js"], Number(port ?? 8124));
