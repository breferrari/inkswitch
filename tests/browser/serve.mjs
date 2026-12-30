// Serves the page that reads to this computer alone: `node tests/browser/serve.mjs`, after `npm ci --ignore-scripts` in that folder.
import { serve } from "./server.mjs";

serve(["read.html", "read.css", "page.js", "reader/reader.js", "reader/guard.js", "node_modules/esptool-js/bundle.js", "node_modules/esptool-js/lib/md5.js"], Number(process.argv[2] ?? 8123));
