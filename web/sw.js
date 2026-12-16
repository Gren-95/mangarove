// The server puts `const VERSION = "...";` above this line, so every release installs anew.
"use strict";
const SHELL = `shell-${VERSION}`;
const PATIENCE = 4000; // ms to wait for the network when a saved copy exists

/** Pages are stored without their quality, so they are found whatever is chosen later. */
const keyOf = (url) => {
  const key = new URL(url);
  if (key.pathname.startsWith("/img/")) key.searchParams.delete("q");
  return key.href;
};

self.addEventListener("install", (e) => e.waitUntil((async () => {
  const page = await fetch("/offline", { cache: "no-store" });
  if (!page.ok || page.redirected) throw new Error("offline page"); // signed out: try again later
  const cache = await caches.open(SHELL);
  const assets = (await page.clone().text()).match(/\/static\/[\w.-]+(\?v=\w+)?/g) ?? [];
  await cache.addAll([...new Set(assets)]);
  await cache.put("/offline", page);
  await self.skipWaiting();
})()));

self.addEventListener("activate", (e) => e.waitUntil((async () => {
  for (const name of await caches.keys()) if (name.startsWith("shell-") && name !== SHELL) await caches.delete(name);
  await self.clients.claim();
})()));

const savedFirst = async (request) => (await caches.match(keyOf(request.url))) ?? fetch(request);

async function networkFirst(request) {
  const saved = await caches.match(keyOf(request.url));
  const network = fetch(request);
  try {
    const late = new Promise((_, reject) => { if (saved) setTimeout(reject, PATIENCE); });
    const reply = await Promise.race([network, late]);
    if (reply.status < 500) return reply;
    if (!saved) return reply;
  } catch {
    network.catch(() => {});
  }
  if (saved) return saved;
  return (request.mode === "navigate" && (await caches.match("/offline"))) || Response.error();
}

self.addEventListener("fetch", (e) => {
  const { request } = e;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== location.origin) return;
  if (/^\/(static|img|cover)\//.test(url.pathname)) e.respondWith(savedFirst(request));
  else if (request.mode === "navigate" || url.pathname.startsWith("/part/")) e.respondWith(networkFirst(request));
});
