// The server puts `const VERSION = "...";` above this line, so every release installs anew, and
// `const NEW_CHAPTERS`, the title of a push in the reader's language.
"use strict";
const SHELL = `shell-${VERSION}`;
const PATIENCE = 4000; // ms to wait for the network when a saved copy exists
const PROBE_AFTER = 2000; // ms without an answer before asking whether the server is there at all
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
  await cache.addAll([...new Set(assets)]);
  await cache.put(at("/offline"), page);
  await self.skipWaiting();
})()));

self.addEventListener("activate", (e) => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (name.startsWith("shell-") && name !== SHELL) await caches.delete(name);
  await self.clients.claim();
})()));

/** When the server last answered anything through this worker (ms). */
let lastAnswer = 0;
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
  await wait(PROBE_AFTER);
  for (;;) {
    const answer = await probe();
    if (answer === "yes") return new Promise(() => {}); // slow for a reason, such as a source behind a browser check
    // A late answer while other requests still get theirs is a busy connection, such as a phone
    // loading many covers at once, not a lost one: ask again. With no answers at all, it is lost.
    if (answer === "no" || lastAnswer < since) throw new Error("unreachable");
  }
}

/** The page with the kept chapters, saying what went wrong. */
async function offlinePage(reason) {
  const page = await caches.match(at("/offline"));
  if (!page) return null;
  const html = (await page.text()).replace("<html ", `<html data-offline="${reason}" `);
  return new Response(html, { headers: page.headers });
}

async function networkFirst(request) {
  const saved = await caches.match(keyOf(request.url));
  const network = fetch(request);
  network.then(answered, () => {});
  let reply = null, reason;
  try {
    const racers = [network, unreachable()];
    if (saved) racers.push(wait(PATIENCE).then(() => { throw new Error("slow"); }));
    reply = await Promise.race(racers);
    if (reply.status < 500) return reply;
    // Mangarove's own error page: Suwayomi or a source failed, Mangarove itself is fine.
    if (reply.headers.has("x-mangarove-error")) return saved ?? reply;
    reason = "down"; // the proxy answered for a Mangarove that is not running
  } catch (error) {
    reason = error.message === "slow" ? "slow" : self.navigator.onLine === false ? "network" : "unreachable";
  }
  if (saved) return saved;
  if (request.mode === "navigate") {
    const page = await offlinePage(reason);
    if (page) return page;
  }
  return reply ?? Response.error();
}

self.addEventListener("fetch", (e) => {
  const { request } = e;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== location.origin) return;
  if (!url.pathname.startsWith(`${BASE}/`)) return;
  if (/^\/(static|img|cover)\//.test(own(url))) e.respondWith(savedFirst(request));
  else if (request.mode === "navigate" || own(url).startsWith("/part/")) e.respondWith(networkFirst(request));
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
