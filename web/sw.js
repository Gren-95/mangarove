// The server puts `const VERSION = "...";` above this line, so every release installs anew, and
// `const NEW_CHAPTERS`, the title of a push in the reader's language.
"use strict";
const SHELL = `shell-${VERSION}`;
const PAGES = `pages-${VERSION}`; // lists and titles as they last were, for when the server is away
const MOST_PAGES = 40;
const PATIENCE = 4000; // ms to wait for the network when a saved copy exists
const PROBE_AFTER = 2000; // ms without an answer before asking whether the server is there at all
const PROBE_AGAIN_AFTER = 500; // the same when it was away a moment ago; its answer, if any, comes first
const PROBE_LIMIT = 2000; // ms that question may take
// Under a path, such as example.com/manga (BASE_PATH), this worker's scope holds it.
const BASE = new URL(self.registration.scope).pathname.replace(/\/$/, "");
const at = (path) => BASE + path;
const own = (url) => url.pathname.slice(BASE.length); // the address within Mangarove

/** Pages are stored without their quality, so they are found whatever is chosen later. */
const keyOf = (url) => {
  const key = new URL(url);
  if (own(key).startsWith("/img/")) { key.searchParams.delete("q"); key.searchParams.delete("t"); key.searchParams.delete("w"); key.searchParams.delete("retry"); }
  return key.href;
};

self.addEventListener("install", (e) => e.waitUntil((async () => {
  const page = await fetch(at("/offline"), { cache: "no-store" });
  if (!page.ok || page.redirected) throw new Error("offline page"); // signed out: try again later
  const cache = await caches.open(SHELL);
  const assets = (await page.clone().text()).match(new RegExp(`${BASE.replace(/[.]/g, "\\.")}/static/[\\w.-]+(\\?v=\\w+)?`, "g")) ?? [];
  await cache.addAll([...new Set(assets), at("/static/paper.webp")]);
  await cache.put(at("/offline"), page);
  await cache.add(at("/not-connected"));
  await self.skipWaiting();
})()));

self.addEventListener("activate", (e) => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (/^(shell|pages)-/.test(name) && name !== SHELL && name !== PAGES) await caches.delete(name);
  await self.clients.claim();
})()));

/** When the server last answered anything through this worker (ms). */
let lastAnswer = 0;
/** When it was last found out of reach: until it answers again, the next page asks sooner. */
let lostAt = 0;
const answered = (reply) => { lastAnswer = Date.now(); return reply; };

const savedFirst = async (request) => (await caches.match(keyOf(request.url))) ?? fetch(request).then(answered);

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Whether the server answers at all: "yes" (a sign in redirect is an answer too), "no", or
 *  "late" when the question itself took too long. */
async function probe() {
  try {
    const reply = await fetch(at("/healthz"), { cache: "no-store", redirect: "manual", priority: "high", signal: AbortSignal.timeout(PROBE_LIMIT) });
    answered();
    return reply.type === "opaqueredirect" || reply.ok ? "yes" : "no";
  } catch (error) {
    return error.name === "TimeoutError" ? "late" : "no";
  }
}

/** Rejects once the server is known to be out of reach; never settles while it answers. */
async function unreachable() {
  const since = Date.now();
  await wait(lostAt > lastAnswer ? PROBE_AGAIN_AFTER : PROBE_AFTER);
  for (;;) {
    const answer = await probe();
    if (answer === "yes") return new Promise(() => {}); // slow for a reason, such as a source behind a browser check
    // A late answer while other requests still get theirs is a busy connection, such as a phone
    // loading many covers at once, not a lost one: ask again. With no answers at all, it is lost.
    if (answer === "no" || lastAnswer < since) throw new Error("unreachable");
  }
}

/** A saved page, saying what went wrong and, for a copy, when it was made (web/offline.js shows both). */
async function saying(page, reason) {
  const html = (await page.text()).replace("<html ", `<html data-offline="${reason}" data-kept="${page.headers.get("x-kept") ?? ""}" `);
  return new Response(html, { headers: page.headers });
}

/** Pages worth seeing as they last were. Not the reader: chapters are kept on request. */
const isKeptPage = (url) => /^\/(updates|history|bookmarks|favourites|calendar|stats|m\/\d+)?$/.test(own(url));

/** Keeps a copy of a page that just came. */
async function keepPage(url, reply) {
  const html = await reply.text();
  // Private titles are on it now: such a page is never kept. Copies from before what is private
  // changed go.
  const mark = html.match(/<html [^>]*data-private="(\w*)"/)?.[1] ?? "";
  if (mark === "shown") return;
  let cache = await caches.open(PAGES);
  const known = await (await cache.match(at("/private-mark")))?.text();
  if (known !== mark) {
    await caches.delete(PAGES);
    cache = await caches.open(PAGES);
    await cache.put(at("/private-mark"), new Response(mark));
  }
  const headers = new Headers(reply.headers);
  headers.set("x-kept", Date.now());
  await cache.delete(url, { ignoreVary: true }); // so the latest is the last of the keys
  await cache.put(url, new Response(html, { headers }));
  for (const [, asset] of html.matchAll(new RegExp(`"(${BASE.replace(/[.]/g, "\\.")}/static/[\\w.-]+(?:\\?v=\\w+)?)"`, "g"))) {
    if (!(await caches.match(asset))) await cache.add(asset);
  }
  const pages = (await cache.keys()).filter((key) => isKeptPage(new URL(key.url)));
  for (const old of pages.slice(0, -MOST_PAGES)) await cache.delete(old, { ignoreVary: true });
}

/** The copy of a page. The library opens as it was last seen, however it was sorted. */
async function copyOf(url) {
  const cache = await caches.open(PAGES);
  const exact = await cache.match(url, { ignoreVary: true });
  if (exact || own(url) !== "/" || url.searchParams.has("cat")) return exact;
  const last = (await cache.keys()).map((key) => new URL(key.url)).findLast((key) => own(key) === "/" && !key.searchParams.has("cat"));
  return last && cache.match(last, { ignoreVary: true });
}

async function networkFirst(event) {
  const { request } = event, url = new URL(request.url);
  // Chapters kept on request and the shell; copies of other pages come last, and say they are copies.
  const saved = isKeptPage(url) ? undefined : await caches.match(keyOf(request.url));
  const network = fetch(request);
  network.then(answered, () => {});
  let reply = null, reason;
  try {
    const racers = [network, unreachable()];
    if (saved) racers.push(wait(PATIENCE).then(() => { throw new Error("slow"); }));
    reply = await Promise.race(racers);
    if (reply.ok && request.mode === "navigate" && isKeptPage(url)) event.waitUntil(keepPage(url, reply.clone()).catch(() => {}));
    if (reply.status < 500) return reply;
    // Mangarove's own error page: Suwayomi or a source failed, Mangarove itself is fine.
    if (reply.headers.has("x-mangarove-error")) return saved ?? reply;
    reason = "down"; // the proxy answered for a Mangarove that is not running
  } catch (error) {
    reason = error.message === "slow" ? "slow" : self.navigator.onLine === false ? "network" : "unreachable";
  }
  if (reason !== "slow") lostAt = Date.now();
  if (saved) return own(url) === "/offline" ? saying(saved, reason) : saved;
  // Not on to another page: the one asked for, as it last was, or one that waits for it.
  if (request.mode === "navigate") {
    const page = (await copyOf(url)) ?? (await caches.match(at("/not-connected")));
    if (page) return saying(page, reason);
  }
  return reply ?? Response.error();
}

self.addEventListener("fetch", (e) => {
  const { request } = e;
  const url = new URL(request.url);
  if (url.origin === location.origin && own(url) === "/logout") e.waitUntil(caches.delete(PAGES)); // signed out: no copies stay
  if (request.method !== "GET" || url.origin !== location.origin) return;
  if (!url.pathname.startsWith(`${BASE}/`)) return;
  if (/^\/(static|img|cover)\//.test(own(url))) e.respondWith(savedFirst(request));
  else if (request.mode === "navigate" || own(url).startsWith("/part/")) e.respondWith(networkFirst(e));
});

/* ---- notifications (Web Push) ---- */
// A push carries nothing: what is new comes from Mangarove itself, over this site's connection.
self.addEventListener("push", (e) => e.waitUntil((async () => {
  let note = { title: NEW_CHAPTERS, body: "", url: "/updates", count: 0 }; // addresses within Mangarove
  try {
    const reply = await fetch(at("/api/push/latest"), { cache: "no-store", redirect: "error" });
    if (reply.ok) note = { ...note, ...(await reply.json()) };
  } catch {
    // Signed out, or the server is away: the plain message still says there is news.
  }
  if (note.count > 0) self.navigator.setAppBadge?.(note.count).catch(() => {});
  const url = typeof note.url === "string" && note.url.startsWith("/") && !note.url.startsWith("//") ? at(note.url) : at("/updates");
  await self.registration.showNotification(note.title, { body: note.body, icon: at("/static/icon-192.png"), tag: "new-chapters", data: { url } });
})()));

self.addEventListener("notificationclick", (e) => {
  e.notification.close();
  e.waitUntil((async () => {
    const url = new URL(e.notification.data?.url ?? at("/updates"), self.location.origin).href;
    const windows = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
    const open = windows.find((w) => new URL(w.url).origin === self.location.origin);
    if (open) {
      await open.focus();
      return open.navigate(url);
    }
    return self.clients.openWindow(url);
  })());
});
