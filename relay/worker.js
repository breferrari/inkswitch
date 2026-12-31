// What the host starts. listed.js is made by build.mjs.
import { PAGE } from "./allowed.js";
import { listed } from "./listed.js";
import { pass } from "./pass.js";

export default { fetch: (request) => pass(request, { listed, mayAsk: (origin) => origin === PAGE }) };
