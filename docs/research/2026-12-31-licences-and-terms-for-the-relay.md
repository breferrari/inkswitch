# May a relay pass the firmwares on, and what do the host and GitHub say?

2026-12-31. Task ISW-124, for FR-031 of `specs/002-web-installer/spec.md`. Every page was read on that day. Nobody was asked. This is what the texts say, and no legal opinion. What follows from it for inkswitch is not decided here.

**In short**

- **CrossPoint:** its firmware is under GPLv3, by its own word. That licence allows passing the file on, and asks for clear directions to the source next to it.
- **CrossInk:** its repository says MIT, and nothing about the firmware as a whole. The released file has wolfSSL in it, which is under the GPL, as CrossPoint's has. So what GPLv3 asks for applies to it too, by all that was found.
- **The nightly** of CrossPoint has the same licence text. It is in no list of GitHub's that was found, so the relay cannot pass it on.
- **Cloudflare Workers:** size, bandwidth and time are no obstacle, also in the free plan. Logs can be switched off. **One sentence of the terms is not clear:** it forbids "a virtual private network or other similar proxy services".
- **GitHub:** no sentence was found that forbids it. One general sentence on use of "the Service" could be read widely.

## The firmwares

### CrossPoint, 2.1.0

- [LICENSE](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/LICENSE): "This MIT license covers original CrossPoint code, except where a file states other terms." And: "The combined firmware executable uses GPLv3 because it includes wolfSSL."
- [licenses/README.md](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/licenses/README.md): "The release `LICENSE` identifies the source revision and the SDK revision. It also lists the source packages for the libraries that PlatformIO downloads. Keep these sources and this license file available with the firmware downloads."
- That file is an asset of the release: [LICENSE of 2.1.0](https://github.com/crosspoint-reader/crosspoint-reader/releases/download/2.1.0/LICENSE), 881,685 bytes. It names the commit, the SDK's commit, and a source archive.
- The same README leaves two questions open: "Russian, Swedish, and Ukrainian hyphenation patterns use LPPL terms. Their compatibility with the combined GPL firmware remains an open question. The source requirements for some platform binary libraries also remain open."
- **2.0.0, the version before,** has wolfSSL in its [`platformio.ini`](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.0.0/platformio.ini) too. Its [LICENSE](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.0.0/LICENSE) is MIT alone and does not say that the firmware is under GPLv3. Its release has no LICENSE file.

### The nightly of CrossPoint

- The LICENSE of the branch `develop` is the same text as that of 2.1.0, at [commit c6539a7](https://github.com/crosspoint-reader/crosspoint-reader/blob/c6539a7ca872b96cd467e8e542360cd30554c408/LICENSE).
- [crosspointreader.com](https://crosspointreader.com) has its nightly builds on a page called "Nightly & Custom Builds" at `/login`. None of the 43 releases on GitHub is called a nightly.
- Its [terms](https://crosspointreader.com/terms) say: "Nothing in these terms limits the rights those licenses give you." They ask not to "use automated tools to create accounts or scrape the service in bulk".

### CrossInk, 2.1.0

- [LICENSE](https://github.com/uxjulia/CrossInk/blob/v2.1.0/LICENSE) is the MIT text and has nothing after it. The README, `licenses/`, the notes of the release and its assets say nothing about a licence of the firmware file. No text of the GPL is in the repository.
- [`platformio.ini`](https://github.com/uxjulia/CrossInk/blob/v2.1.0/platformio.ini) builds with `-DFREEINK_NET_WOLFSSL=1` and `wolfssl/Arduino-wolfSSL @ 5.7.2`. The build for the X4 Pro takes both from there. 2.0.0 has the same.
- The released file for the X4 Pro (SHA-256 `77e76a2d…`) has messages of wolfSSL in it, such as `[SecureClient] wolfSSL_connect failed`.
- wolfSSL 5.7.2, [LICENSING](https://github.com/wolfSSL/wolfssl/blob/v5.7.2-stable/LICENSING): "either licensed for use under the GPLv2 (or at your option any later version) or a standard commercial license". Nothing was found that says that CrossInk has a commercial one.
- The build also has parts under Apache-2.0, such as ESP-IDF. [The FSF](https://www.gnu.org/licenses/license-list.html#apache2) calls that licence "compatible with version 3 of the GNU GPL" and "not compatible with GPL version 2". So version 3 is the one that fits. This is a conclusion, and CrossInk does not say it.
- It has hyphenation patterns under LPPL too (`assets/hyphenation-extra/licenses`), so CrossPoint's open question may be there as well. Which of them are in the file was not looked at.
- The source of the version is at its tag, [v2.1.0](https://github.com/uxjulia/CrossInk/tree/v2.1.0), with the SDK as a submodule.

### What GPLv3 asks for

From [its text](https://www.gnu.org/licenses/gpl-3.0.txt):

- Section 0: "To "convey" a work means any kind of propagation that enables other parties to make or receive copies." No exception for a relay was found in it.
- Section 6: "You may convey a covered work in object code form under the terms of sections 4 and 5, provided that you also convey the machine-readable Corresponding Source under the terms of this License, in one of these ways".
- Section 6d, for a file from a server: "the Corresponding Source may be on a different server (operated by you or a third party) that supports equivalent copying facilities, provided you maintain clear directions next to the object code saying where to find the Corresponding Source. Regardless of what server hosts the Corresponding Source, you remain obligated to ensure that it is available for as long as needed".
- Section 4, which 6 names: "give all recipients a copy of this License along with the Program."

So next to the choice of a version belong a link to the source of that very version, and to the licence. For CrossPoint 2.1.0 the LICENSE of the release has both. GitHub's archive of a tag leaves out the submodules, says CrossPoint's README.

## Cloudflare Workers

### Terms

- [Terms for the delivery network](https://www.cloudflare.com/service-specific-terms-application-services/), last updated on 2026-12-14: "Unless you are an Enterprise customer, Cloudflare offers specific Paid Services (e.g., the Developer Platform, Images, and Stream) that you must use in order to serve video and other large files via the CDN." They name the Developer Platform, which has Workers, under "Paid Services". Whether its free plan counts as one is not said there.
- [Terms for the Developer Platform](https://www.cloudflare.com/service-specific-terms-developer-platform/), same date: "Cloudflare may temporarily limit your storage and/or the number of requests you can make or receive using the Developer Platform if processing such requests would put an undue burden on the Cloudflare network". No limit for files is in them. The user warrants to use it in accordance with "any applicable third-party terms".
- [General terms](https://www.cloudflare.com/terms/), 2.2.1 (j): one may not "use the Services to provide a virtual private network or other similar proxy services". The [version from 2027-01-15](https://www.cloudflare.com/terms-update/) has the same sentence. What "similar" covers is not said.
- Against a wide reading of it: Cloudflare's own documentation has a [CORS header proxy](https://developers.cloudflare.com/workers/examples/cors-header-proxy/) as an example for Workers, "Add the necessary CORS headers to a third party API response." An example is no permission.

### Limits

From [Limits](https://developers.cloudflare.com/workers/platform/limits/) and [Pricing](https://developers.cloudflare.com/workers/platform/pricing/):

| What | Free plan |
|---|---|
| Requests | 100,000 a day for the account. After that an error 1027 |
| CPU time | 10 ms for a request. "Waiting on network requests (such as `fetch()` calls, KV reads, or database queries) does **not** count toward CPU time." |
| Size of an answer | "No enforced limit" |
| Time of a request | No limit "as long as the client remains connected" |
| Memory | 128 MB, for all requests that one instance has at a time |
| Requests of its own | 50 for each request. The relay makes 2 |
| Traffic | The paid plan, from 5 USD a month, has "no additional charges for data transfer (egress) or throughput (bandwidth)". For the free plan the page names no limit |

- [Streams](https://developers.cloudflare.com/workers/runtime-apis/streams/): "If your Worker only forwards subrequest responses to the client verbatim without reading their body text, then its body handling is already optimal". The relay does that. Files for the X4 Pro in the two lists are 5.3 to 6.1 MB.
- [workers.dev](https://developers.cloudflare.com/workers/configuration/routing/workers-dev/), the address without a domain of one's own, "is intended for personal or hobby projects that aren't business-critical".

### Logs

- [Workers Logs](https://developers.cloudflare.com/workers/observability/logs/workers-logs/): "All newly created Workers will come with the observability setting enabled by default." An entry has the address asked for and the headers of the request. `observability.enabled = false` switches it off, and `invocation_logs = false` the entry for each request. `relay/wrangler.toml` has both.
- [Real-time logs](https://developers.cloudflare.com/workers/observability/logs/real-time-logs/) can still be watched by whoever holds the account. They are not stored.
- Metrics, which count requests, stay on. No switch for them was found.
- Cloudflare itself: "Cloudflare may monitor and inspect the traffic on the Cloudflare network, including any related logs, as necessary to perform the Services or protect the security or integrity of Cloudflare's network" ([general terms](https://www.cloudflare.com/terms/), 2.5). So "logs nothing" can be said of the relay, and not of its host.
- [To GitHub](https://developers.cloudflare.com/fundamentals/reference/http-headers/) the host adds `CF-Worker`, the name of the host that asks.

## GitHub

- [About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases): "There is no limit on the total size of a release, nor bandwidth usage."
- [Terms of Service](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service), effective 2026-04-27, D.8: "Unless specifically set forth herein, these Terms do not restrict lawful access to or use of the contents of public repositories by third parties, or by GitHub or its Affiliates."
- [Acceptable Use Policies](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies), 6: "You will not reproduce, duplicate, copy, sell, resell or exploit any portion of the Service, use of the Service, or access to the Service without our express written permission." Whether a file that a user released is a "portion of the Service" is not said.
- The same, 4, forbids "using our servers for any form of excessive automated bulk activity, to place undue burden on our servers through automated means". The same, 9, lets GitHub "throttle your file hosting" if use is "significantly excessive". No number is given. The relay asks only when an owner chose a file.

## What was tried

- On 2026-12-31 GitHub answered a request for a release file with one redirect to `release-assets.githubusercontent.com`, also without a `User-Agent`. Neither answer allowed another page to read it. The second gave the length.
- The relay as it is built for the host ran on a computer in [workerd](https://github.com/cloudflare/workerd) 2026-12-29, Cloudflare's own runtime. CrossInk 2.1.0 came through with its length and the SHA-256 of GitHub's list. With a stand-in for GitHub, a transfer that broke was an error for the client, and a slow one of 12 seconds came through whole.

## Not verified

- Anything on Cloudflare's network: the CPU time that is counted, and whether GitHub limits requests from its shared addresses.
- What Cloudflare means by "similar proxy services". Only Cloudflare can say.
- Whether CrossInk's author sees the firmware as under GPLv3. Only they can say.
- The two questions that CrossPoint leaves open.
- How the nightly builds are offered behind the login.
