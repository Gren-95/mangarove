"use strict";
// Chapters kept on this device, and progress made without a connection.
// A damaged entry is kept aside and started afresh, so one bad value never stops the page; a full
// storage is said, not hidden.
const deviceStore = (key) => ({
  read() {
    const text = localStorage.getItem(key);
    try {
      const all = JSON.parse(text ?? "{}");
      if (all && typeof all === "object" && !Array.isArray(all)) return all;
    } catch { /* below */ }
    try { localStorage.setItem(`${key}-damaged`, text); localStorage.removeItem(key); } catch { /* full: at least go on */ }
    return {};
  },
  edit(change) {
    const all = this.read();
    change(all);
    try {
      localStorage.setItem(key, JSON.stringify(all));
    } catch {
      tell("This device has no room left to save that. Remove some chapters kept on it.");
    }
  },
});
const onDevice = deviceStore("on-device"); // chapter id -> { manga, title, name, pages, bytes, isRead }
const unsent = deviceStore("unsent"); // chapter id -> last progress the server does not know
const PAGES_AT_ONCE = 3;
const cacheName = (id) => `chapter-${id}`;

// The quality part of a page's address. Grey pages are made as wide as the screen (or the window,
// when narrower), in steps of 100 pixels so that pages stay in the browser's cache.
const pageQuery = () => {
  const { quality, trim } = document.documentElement.dataset;
  const width = Math.ceil((Math.min(screen.width, innerWidth) * (devicePixelRatio || 1)) / 100) * 100;
  return `${quality === "original" ? "" : `&q=${quality}`}${quality === "grey" ? `&w=${width}` : ""}${trim === "on" ? "&t=1" : ""}`;
};

// A live region: it stays on the page, empty when there is nothing to say, so screen readers
// announce each message. A message stays while it is pointed at or has the focus.
const toast = document.getElementById("toast");
let toastTimer = 0;
function clearToast(after) {
  clearTimeout(toastTimer);
  toastTimer = setTimeout(function again() {
    if (toast.matches(":hover, :focus-within")) toastTimer = setTimeout(again, 1000);
    else toast.replaceChildren();
  }, after);
}
function tell(text, isDone = true) {
  toast.textContent = text;
  clearTimeout(toastTimer);
  if (isDone) clearToast(4000);
}

/* ---- saving ---- */
async function get(url) {
  const reply = await fetch(url);
  if (!reply.ok || reply.redirected) throw new Error(`${url}: ${reply.status}`);
  return reply;
}

async function keepChapter(id) {
  if (onDevice.read()[id]) return;
  const page = await get(at(`/r/${id}`));
  const html = new DOMParser().parseFromString(await page.clone().text(), "text/html");
  const part = html.querySelector(".part");
  const cache = await caches.open(cacheName(id));
  try {
    await cache.put(at(`/r/${id}`), page);
    await cache.put(at(`/part/${id}`), new Response(part.outerHTML, { headers: { "content-type": "text/html; charset=utf-8" } }));
    // The page only works with the scripts and styles it was made with.
    const assets = [...html.querySelectorAll(`[src^='${at("/static/")}'], link[href^='${at("/static/")}']`)].map((e) => e.getAttribute("src") ?? e.getAttribute("href"));
    await cache.addAll([...new Set(assets)]);
    const manga = html.querySelector("#top [data-back]").getAttribute("href").split("/").pop(); // its title page, /m/<id>
    await cache.put(at(`/cover/${manga}`), await get(at(`/cover/${manga}`))).catch(() => {});

    const pages = [...part.querySelectorAll("img")].map((img) => img.dataset.src);
    const waiting = [...pages];
    let bytes = 0, done = 0;
    const work = async () => {
      for (let src; (src = waiting.shift());) {
        const image = await (await get(`${src}${pageQuery()}`)).blob();
        await cache.put(src, new Response(image, { headers: { "content-type": image.type } }));
        bytes += image.size;
        tell(`Saving ${part.dataset.name}: ${++done} of ${pages.length}`, false);
      }
    };
    await Promise.all(Array.from({ length: PAGES_AT_ONCE }, work));
    onDevice.edit((all) => {
      all[id] = { manga, title: html.title, name: part.dataset.name, pages: pages.length, bytes, isRead: "read" in part.dataset, at: Date.now() };
    });
  } catch (error) {
    await caches.delete(cacheName(id));
    throw error;
  }
}

/* ---- room on the device: a limit, and removing what was read ---- */
const RULES = "device-rules";
const deviceRules = () => {
  try { return { limit: 0, full: "stop", dropRead: false, ...JSON.parse(localStorage.getItem(RULES) || "{}") }; } catch { return { limit: 0, full: "stop", dropRead: false }; }
};
const keptBytes = () => Object.values(onDevice.read()).reduce((sum, c) => sum + c.bytes, 0);
/** Whether there is room for one more chapter; removes the oldest read ones first when chosen. */
async function makeRoom(keeping) {
  const { limit, full } = deviceRules();
  if (!limit || keptBytes() < limit) return true;
  if (full !== "oldest") return false;
  const spare = Object.entries(onDevice.read()).filter(([id, c]) => c.isRead && !keeping.includes(String(id))).sort(([, a], [, b]) => a.at - b.at);
  for (const [id] of spare) {
    await dropChapters([id]);
    if (keptBytes() < limit) return true;
  }
  return false;
}

async function keepChapters(ids) {
  if (!("serviceWorker" in navigator)) return tell("This browser cannot keep chapters.");
  navigator.storage?.persist?.(); // ask the browser not to clear them
  let kept = 0;
  try {
    for (const id of ids) {
      if (!(await makeRoom(ids.map(String)))) {
        return tell(`The limit for this device is reached${kept ? `: ${kept} of ${ids.length} chapters were saved` : ""}. Change it under On this device.`);
      }
      await keepChapter(id); kept++; showDevice();
    }
    tell(kept === 1 ? "Saved on this device" : `${kept} chapters saved on this device`);
  } catch (error) {
    tell(error.name === "QuotaExceededError" ? "There is no room left on this device." : `Saving stopped. ${kept} of ${ids.length} chapters were saved.`);
  }
}

async function dropChapters(ids) {
  for (const id of ids) await caches.delete(cacheName(id));
  onDevice.edit((all) => { for (const id of ids) delete all[id]; });
  showDevice();
}

/** Marks everything on the page that is kept on this device. */
function showDevice() {
  const all = onDevice.read();
  for (const item of document.querySelectorAll(".chapter, .part")) item.toggleAttribute("data-device", item.dataset.id in all);
  dispatchEvent(new CustomEvent("device"));
}

/* ---- progress ---- */
const post = (body, keepalive) =>
  fetch(at("/api/progress"), { method: "POST", keepalive, headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });

/** Sends progress, or keeps it until the server can be reached. */
async function saveProgress(body, keepalive = false) {
  if (body.read) onDevice.edit((all) => { if (all[body.id]) all[body.id].isRead = true; });
  // Removed once read, when chosen: the open page already has its pictures.
  if (body.read && deviceRules().dropRead && onDevice.read()[body.id]) dropChapters([String(body.id)]);
  unsent.edit((all) => { all[body.id] = { ...body, read: body.read || !!all[body.id]?.read }; });
  await sendProgress(body.id, keepalive);
}

async function sendProgress(id, keepalive) {
  const body = unsent.read()[id];
  if (!body) return true;
  try {
    const reply = await post(body, keepalive);
    // Signed out or server down: keep it. A refusal will not get better by trying again.
    if (reply.redirected || reply.status >= 500 || reply.status === 401 || reply.status === 403) return false;
  } catch {
    return false;
  }
  unsent.edit((all) => { if (JSON.stringify(all[id]) === JSON.stringify(body)) delete all[id]; });
  return true;
}

async function sendAll() {
  let sent = 0;
  for (const id of Object.keys(unsent.read())) {
    if (!(await sendProgress(id, false))) return;
    sent++;
  }
  if (sent) markChanged();
}

/* ---- the page that lists them ---- */
const size = (bytes) => (bytes < 1e6 ? `${Math.ceil(bytes / 1e3)} KB` : bytes < 1e9 ? `${(bytes / 1e6).toFixed(0)} MB` : `${(bytes / 1e9).toFixed(1)} GB`);
const deviceList = document.getElementById("device-list");
function listDevice() {
  const hidden = new Set((document.getElementById("device").dataset.hidden || "").split(",").filter(Boolean));
  const chapters = Object.entries(onDevice.read()).filter(([, c]) => !hidden.has(String(c.manga))).sort(([, a], [, b]) => a.title.localeCompare(b.title) || a.name.localeCompare(b.name, undefined, { numeric: true }));
  document.getElementById("device-empty").hidden = chapters.length > 0;
  document.getElementById("device-tools").hidden = !chapters.length;
  document.getElementById("device-total").textContent = `${chapters.length} ${chapters.length === 1 ? "chapter" : "chapters"}, ${size(chapters.reduce((sum, [, c]) => sum + c.bytes, 0))}`;
  document.getElementById("device-read").hidden = !chapters.some(([, c]) => c.isRead);
  const row = document.getElementById("device-row").content;
  const perTitle = {};
  for (const [, c] of chapters) perTitle[c.title] = (perTitle[c.title] || 0) + c.bytes;
  let title = "";
  deviceList.replaceChildren(...chapters.flatMap(([id, chapter]) => {
    const copy = row.cloneNode(true);
    const heading = copy.querySelector("h2");
    if (chapter.title === title) heading.remove(); else heading.textContent = `${title = chapter.title} · ${size(perTitle[chapter.title])}`;
    const link = copy.querySelector("a");
    link.href = at(`/r/${id}`);
    link.toggleAttribute("data-read", chapter.isRead);
    link.firstElementChild.textContent = chapter.name;
    copy.querySelector(".size").textContent = size(chapter.bytes);
    copy.querySelector("button").dataset.drop = id;
    return [...copy.children];
  }));
}
async function showSpace() {
  const { limit } = deviceRules();
  const estimate = await navigator.storage?.estimate?.().catch(() => null);
  const left = estimate?.quota ? `, ${size(Math.max(0, estimate.quota - estimate.usage))} left for this site` : "";
  document.getElementById("device-space").textContent = `${size(keptBytes())} kept${limit ? ` of ${size(limit)} at most` : ""}${left}.`;
}
if (deviceList) {
  addEventListener("device", listDevice);
  addEventListener("device", showSpace);
  const rules = deviceRules();
  const limitField = document.getElementById("device-limit");
  limitField.value = String(rules.limit);
  if (limitField.selectedIndex < 0) limitField.value = "0";
  document.querySelector(`[name="device-full"][value="${rules.full === "oldest" ? "oldest" : "stop"}"]`).checked = true;
  document.getElementById("device-drop-read").checked = rules.dropRead;
  document.getElementById("device-rules").addEventListener("change", () => {
    const full = document.querySelector("[name='device-full']:checked").value;
    localStorage.setItem(RULES, JSON.stringify({ limit: +limitField.value, full, dropRead: document.getElementById("device-drop-read").checked }));
    showSpace();
  });
  // Set by web/sw.js when it shows this page in place of one that could not be loaded.
  const REASONS = {
    network: "This device has no network.",
    unreachable: "The server cannot be reached. Away from home, the VPN may be off.",
    down: "The server answers, but Mangarove is not running.",
    slow: "The server is taking too long.",
  };
  const reason = document.documentElement.dataset.offline || (navigator.onLine ? "" : "network");
  document.getElementById("device-offline").hidden = !reason;
  document.getElementById("device-reason").textContent = REASONS[reason] ?? "";
  // This page stands in for the one that was asked for, so loading it again asks for that one.
  document.getElementById("device-again").addEventListener("click", () => location.reload());
  document.getElementById("device").addEventListener("click", (e) => {
    const button = e.target.closest("button");
    if (button?.dataset.drop) dropChapters([button.dataset.drop]);
    if (button?.id === "device-read") dropChapters(Object.entries(onDevice.read()).filter(([, c]) => c.isRead).map(([id]) => id));
  });
}

showDevice();
addEventListener("pageshow", (e) => { if (e.persisted) showDevice(); });
addEventListener("online", sendAll);
const sending = sendAll();
navigator.serviceWorker?.register(at("/sw.js")).catch(() => {});

/* ---- the site moved: send what this address still holds, then go ---- */
const movedTo = document.getElementById("moved")?.dataset.to;
if (movedTo) Promise.race([sending, new Promise((resolve) => setTimeout(resolve, 3000))]).finally(() => location.replace(movedTo));

/* ---- the optional connection check (Settings > This device) ---- */
// Says once, after two failed looks in a row, which part is missing and what still works; goes
// away by itself, and sends waiting progress then. No looks while the tab is hidden or offline.
const CONNECTION_SAYS = {
  network: "No network. Chapters kept on this device still open.",
  unreachable: "Cannot reach the server. Chapters kept on this device still open.",
  suwayomi: "Suwayomi is not answering. Pages already open still work.",
  signin: "Your sign in has ended.",
};
const connection = { state: "ok", fails: 0, timer: 0, at: 0 };
const checkEvery = () => (+document.documentElement.dataset.check || 0) * 1000;
async function lookAtConnection() {
  if (document.hidden) return;
  let state;
  if (!navigator.onLine) {
    state = "network";
  } else {
    try {
      const reply = await fetch(at("/status"), { redirect: "manual", cache: "no-store", signal: AbortSignal.timeout(4000) });
      // A proxy that asks for a login answers with a redirect: that is not "down".
      if (reply.type === "opaqueredirect" || reply.status === 401 || reply.status === 403) state = "signin";
      else if (!reply.ok) state = "unreachable";
      else state = (await reply.json()).suwayomi ? "ok" : "suwayomi";
    } catch {
      state = navigator.onLine ? "unreachable" : "network";
    }
  }
  connection.at = Date.now();
  connection.fails = state === "ok" ? 0 : connection.fails + 1;
  if (state === "ok" || connection.fails >= 2) showConnection(state);
  showConnectionInAbout(state);
  planLook();
}
function showConnection(state) {
  const line = document.getElementById("connection");
  const was = connection.state;
  if (!line || state === was) return; // said once, not again on every look
  connection.state = state;
  if (state === "ok") {
    line.hidden = true;
    sendAll();
    return;
  }
  line.replaceChildren(CONNECTION_SAYS[state]);
  if (state === "signin") {
    const again = document.createElement("a");
    again.href = location.href;
    again.textContent = "Sign in";
    line.append(again);
  }
  line.hidden = false;
}
function showConnectionInAbout(state) {
  const about = document.getElementById("connection-state");
  if (!about) return;
  const time = new Date(connection.at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  about.textContent = `Connection, checked at ${time}: ${state === "ok" ? "Mangarove and Suwayomi answer." : CONNECTION_SAYS[state]}`;
  about.hidden = false;
}
function planLook() {
  clearTimeout(connection.timer);
  if (!checkEvery() || document.hidden) return;
  // Longer between looks while it stays away, to spare the battery.
  const wait = connection.fails ? Math.min(checkEvery() * 2 ** Math.min(connection.fails - 1, 4), 300000) : checkEvery();
  connection.timer = setTimeout(lookAtConnection, wait);
}
document.addEventListener("visibilitychange", () => { if (!checkEvery()) return; if (document.hidden) clearTimeout(connection.timer); else lookAtConnection(); });
for (const type of ["online", "offline"]) addEventListener(type, () => { if (checkEvery()) lookAtConnection(); });
addEventListener("setting", ({ detail }) => {
  if (detail !== "check") return;
  if (checkEvery()) lookAtConnection();
  else { clearTimeout(connection.timer); showConnection("ok"); }
});
planLook();
