// Asks GitHub what the projects released. The only place that the page may ask, and nothing about a reader goes there.

const PATIENCE = 10000; // ms

/** Fills the `lists` of the rules. Gives false if a project's list did not come. */
export async function fill(lists) {
  const came = await Promise.all(lists.wanted().map((repository) => one(repository, lists).then(() => true, () => false)));
  return came.every(Boolean);
}

async function one(repository, lists) {
  const answer = await fetch(new URL(`../lists/${repository.replace("/", "_")}.json`, import.meta.url), { credentials: "omit", cache: "no-cache", signal: AbortSignal.timeout(PATIENCE) });
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
  const all = await answer.json();
  lists.came(repository);
  for (const release of all) for (const { name, size, digest } of release.assets) lists.add(repository, release.tag_name, name, size, digest ?? "");
}
