"use strict";
// Under a path, such as example.com/manga (BASE_PATH), the server names it here. Addresses in the
// pages already have it; the scripts add it with at(). here() is this page's address without it.
const BASE = document.documentElement.dataset.base || "";
const at = (path) => BASE + path;
const here = () => location.pathname.slice(BASE.length) || "/";
const COOKIE_PATH = BASE || "/";
// Signed out (src/auth.rs): what a script asks for is refused. To the login page, and back after.
{
  const ask = window.fetch.bind(window);
  window.fetch = async (...args) => {
    const reply = await ask(...args);
    if (reply.status !== 401 || !reply.headers.has("x-mangarove-login")) return reply;
    location.assign(at(`/login?next=${encodeURIComponent(here() + location.search)}`));
    return new Promise(() => {}); // the page goes, and what asked never sees the refusal
  };
}
/** Sends a change to Mangarove: JSON, with the header only its own pages send (`is_own_request`). */
const post = (url, body, keepalive = false) =>
  spinWhile(fetch(url, { method: "POST", keepalive, headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) }));

/* ---- what takes a while shows that it goes on; what is quick does not flicker ---- */
const SLOW = 200;
/** The button pressed just now: what it sends is waited for on it. */
let pressed = null;
const press = (button) => { pressed = button; setTimeout(() => { pressed = null; }); };
addEventListener("click", (e) => press(e.target.closest?.("button")), true);
function spinWhile(request) {
  const button = pressed;
  if (!button) return request;
  const timer = setTimeout(() => button.setAttribute("aria-busy", "true"), SLOW);
  return request.finally(() => { clearTimeout(timer); button.removeAttribute("aria-busy"); });
}
{
  const bar = document.getElementById("opening");
  let timer = 0;
  const arrived = () => { clearTimeout(timer); if (bar) bar.hidden = true; };
  const opening = () => {
    arrived();
    if (bar) timer = setTimeout(() => { bar.hidden = false; timer = setTimeout(arrived, 30000); }, SLOW);
  };
  addEventListener("click", (e) => {
    const link = e.target.closest?.("a[href]");
    if (!link || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey || link.target || link.hasAttribute("download") || link.origin !== location.origin) return;
    if (link.hash && link.pathname + link.search === location.pathname + location.search) return;
    // These two go on by script, after stopping the link itself.
    if (!e.defaultPrevented || link.matches("[data-back], [data-replace]")) opening();
  });
  addEventListener("submit", (e) => { if (!e.defaultPrevented && e.target.method !== "dialog") opening(); });
  addEventListener("pagehide", arrived); // a page kept in memory comes back without it
}

/* ---- finding anything by name: Ctrl+K, or the button in the menu ---- */
{
  const find = () => {
    if (window.openFind) return openFind();
    const script = document.createElement("script");
    script.src = document.querySelector("script[src*='/nav.js']").src.replace("/nav.js", "/find.js");
    document.head.append(script); // opens it once it is here
  };
  if (/Mac/.test(navigator.platform)) for (const hint of document.querySelectorAll("[data-find] kbd")) hint.textContent = "⌘K";
  addEventListener("click", (e) => { if (e.target.closest?.("[data-find]")) find(); });
  addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "k" && document.getElementById("find")) { e.preventDefault(); find(); }
  });
}

/* ---- pages fade into each other, and a cover grows into the book on its title's page ---- */
// The book has its name in the page (src/pages/title/view.rs); the cover that leads to it gets the
// same for that moment, on the way there and back. Browsers that cannot do it change pages as before.
{
  // Left out or broken off, a fade is no error: the page changes all the same.
  const calm = (change) => { for (const part of [change.ready, change.finished, change.updateCallbackDone]) part?.catch(() => {}); };
  const pathOf = (address) => (address ? new URL(address).pathname.slice(BASE.length) || "/" : "");
  const lift = (path, change) => {
    if (!/^\/m\/\d+$/.test(path) || document.querySelector(".book")) return;
    const cover = [...document.querySelectorAll(`a[href="${at(path)}"]`)].map((a) => (a.matches(".cover") ? a : a.querySelector(".cover")))
      .find((c) => { const { top, bottom, width } = c?.getBoundingClientRect() ?? {}; return width && bottom > 0 && top < innerHeight; });
    if (!cover) return;
    cover.style.viewTransitionName = "cover";
    const done = () => { cover.style.viewTransitionName = ""; };
    change.finished.then(done, done);
  };
  addEventListener("pageswap", ({ viewTransition: change, activation }) => {
    if (!change) return;
    calm(change);
    const to = pathOf(activation?.entry?.url);
    // Not to or from the reader, whose pages are huge, for a filter on the same page, nor from the
    // page a tracker's site comes back to, which is left before it is drawn.
    if (to === here() || document.getElementById("tracker-callback") || to.startsWith("/r/") || to.endsWith("/continue") || here().startsWith("/r/")) return change.skipTransition();
    lift(to, change);
  });
  addEventListener("pagereveal", ({ viewTransition: change }) => {
    if (!change) return;
    calm(change);
    lift(pathOf(window.navigation?.activation?.from?.url), change);
  });
}

// Going back returns to the page that was left, as it was left.
const store = sessionStorage;
const CHANGED = "changed", LIBRARY = "library", OPENED_FROM = "opened-from";

// Texts in the page's language, from the page itself (src/i18n.rs). tx(key, { n: 3 }) fills
// in {n}; a text that depends on a number comes for sample numbers, and the one of the same plural
// kind as n is used.
const TEXTS = JSON.parse(document.getElementById("texts")?.textContent || "{}");
const PLURALS = new Intl.PluralRules(document.documentElement.lang || "en");
function tx(key, values = {}) {
  let text = TEXTS[key] ?? key;
  if (typeof text === "object") {
    const n = Object.values(values).find((v) => typeof v === "number") ?? 0;
    const kind = PLURALS.select(n);
    text = text[Object.keys(text).find((sample) => PLURALS.select(Number(sample)) === kind) ?? "100"] ?? key;
  }
  return text.replace(/\{([\w-]+)\}/g, (whole, name) => (name in values ? String(values[name]) : whole));
}

/** Reading or marking chapters makes the pages behind this one out of date. */
function markChanged() { store.setItem(CHANGED, Date.now()); }

// When this page was first shown. The server marks every page it sends, so a copy the browser
// kept and shows again on going back is recognised, and keeps its first time.
const made = document.documentElement.dataset.made;
const seen = (() => { try { return JSON.parse(store.getItem("seen") ?? "{}") ?? {}; } catch { return {}; } })();
/** Shown before: the browser took it from its cache instead of asking the server. */
const isCopy = made in seen;
if (!isCopy) {
  seen[made] = Date.now();
  // Only the latest pages matter; going back further is rare.
  const latest = Object.entries(seen).sort(([, a], [, b]) => b - a).slice(0, 100);
  store.setItem("seen", JSON.stringify(Object.fromEntries(latest)));
}
const openedAt = seen[made];
/** Loads the page again, saying so to a page script that wants to keep its place (web/browse.js). */
function reloadStale() {
  sessionStorage.setItem("stale-reload", location.href);
  location.reload();
}
/** Loads the page again if something changed since it was made: in this browser, or elsewhere
 * (work in the background, another device, the Telegram bot), which the server counts. */
async function reloadIfStale(since) {
  // Never the reader: reading itself changes things, and a reload would lose the place on the page.
  // Nor a copy shown while the server is away (web/sw.js): it would come back the same.
  if (here().startsWith("/r/") || document.documentElement.dataset.offline) return;
  if (+store.getItem(CHANGED) > since) return reloadStale();
  const made = document.documentElement.dataset.changes;
  if (made === undefined) return;
  try {
    const reply = await fetch(at("/api/changes"), { cache: "no-store", headers: { "x-mangarove": "1" } });
    if (reply.ok && (await reply.text()).trim() !== made) reloadStale();
  } catch { /* offline: the copy is all there is */ }
}
addEventListener("pageshow", (e) => {
  // Out of date, whether kept in memory or in the browser's cache. A new page is never reloaded: its
  // first pageshow comes once its images are in, and by then reading has changed things.
  if (e.persisted || isCopy) reloadIfStale(openedAt);
});
// Back to the app after a while elsewhere, as on a phone: the same, unless one is busy on the page.
{
  let leftAt = 0;
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) { leftAt = Date.now(); return; }
    const isBusy = document.querySelector("dialog[open], body.selecting") || document.activeElement?.matches("input:not([type=radio],[type=checkbox]), textarea, select");
    if (leftAt && Date.now() - leftAt > 5000 && !isBusy) reloadIfStale(leftAt);
  });
}

// Opened just after reading: the last progress can reach the server after this page was made,
// for example when leaving the reader with the phone's back gesture. Ask once, and reload if so.
const ASK_WITHIN = 15000, ASK_AFTER = 400;
{
  const changed = +store.getItem(CHANGED);
  const isFresh = openedAt > Date.now() - 1000; // a new page, not a copy shown again
  if (isFresh && changed && changed <= openedAt && openedAt - changed < ASK_WITHIN && !here().startsWith("/r/")) {
    setTimeout(async () => {
      try {
        const stamp = document.documentElement.dataset.made.split("-")[0];
        const reply = await fetch(at(`/api/stale?made=${stamp}`), { cache: "no-store" });
        if (reply.ok && (await reply.text()) === "1") location.reload();
      } catch { /* the page stays as it is */ }
    }, ASK_AFTER);
  }
}

/** Waits a little for progress still on its way, so the next page shows it. Set by the reader. */
let beforeLeaving = () => Promise.resolve();
const LEAVE_PATIENCE = 1000;
const leave = (go) => Promise.race([beforeLeaving(), new Promise((resolve) => setTimeout(resolve, LEAVE_PATIENCE))]).then(go, go);

const rememberLibrary = () => { if (here() === "/") store.setItem(LIBRARY, location.pathname + location.search); };
addEventListener("pagehide", rememberLibrary);
// The last page outside the reader, for the way back out of it.
addEventListener("pagehide", () => { if (!here().startsWith("/r/")) store.setItem(OPENED_FROM, location.pathname + location.search); });

// A second tap while leaving is not a second step back.
let leavingSince = 0;

// Back in the reader leads to its title, and Back there to what opened the reader.
const inReader = here().startsWith("/r/");
const ENTRY_BEHIND = "behind-reader", LEFT_FOR = "left-for", WANTED = "wanted";
// A step back that ended in a chapter goes on to the page meant.
const arrive = () => {
  leavingSince = 0;
  const [since, wanted] = JSON.parse(store.getItem(WANTED) || "[]");
  store.removeItem(WANTED);
  if (inReader && Date.now() - since < 10000) location.replace(wanted);
};
arrive();
addEventListener("pageshow", arrive);
const cameFrom = document.referrer.startsWith(location.origin + BASE + "/") && history.length > 1 ? new URL(document.referrer).pathname.slice(BASE.length).replace(/^\/login$/, "") : "";
// What opened the reader, when that is the entry before it: not after signing in.
if (inReader && !cameFrom.startsWith("/r/")) store.setItem(ENTRY_BEHIND, cameFrom);
{
  const left = JSON.parse(store.getItem(LEFT_FOR) || "null");
  if (!inReader) store.removeItem(LEFT_FOR);
  if (left?.title === location.pathname) history.replaceState({ ...history.state, back: left }, "");
}
const afterReader = history.state?.back;

document.addEventListener("click", (e) => {
  const link = e.target.closest("a[data-back]");
  if (!link || e.ctrlKey || e.metaKey || e.shiftKey) return;
  if (Date.now() - leavingSince < 10000) return e.preventDefault();
  const goBack = (go) => {
    e.preventDefault();
    leavingSince = Date.now();
    leave(go ?? (() => {
      store.setItem(WANTED, JSON.stringify([Date.now(), afterReader?.from || link.href]));
      history.back();
    }));
  };
  if (inReader) {
    const from = store.getItem(OPENED_FROM) || "", title = new URL(link.href).pathname;
    const isBehind = store.getItem(ENTRY_BEHIND);
    if (isBehind && [title, at("/offline")].includes(from.split("?")[0])) return goBack();
    return goBack(() => {
      store.setItem(LEFT_FOR, JSON.stringify({ title, from, isBehind }));
      location.replace(link.href);
    });
  }
  if (afterReader?.isBehind || (cameFrom && !cameFrom.startsWith("/r/"))) return goBack();
  if (afterReader?.from && afterReader.from.split("?")[0] !== location.pathname) link.href = afterReader.from;
  else if (link.getAttribute("href").startsWith(at("/?"))) link.href = store.getItem(LIBRARY) || link.href; // the library as it was left, search included
});

// Filters change this page instead of adding a step to go back through.
document.addEventListener("click", (e) => {
  const link = e.target.closest("a[data-replace]");
  if (!link || e.ctrlKey || e.metaKey || e.shiftKey) return;
  e.preventDefault();
  location.replace(link.href);
});

/* ---- dialogs ---- */
const saveSetting = (key, value) => {
  const secure = location.protocol === "https:" ? "; secure" : "";
  document.cookie = `mangarove_${key}=${value}; path=${COOKIE_PATH}; max-age=31536000; samesite=lax${secure}`;
  document.documentElement.dataset[key === "readerbg" ? "readerBg" : key] = value;
  markChanged(); // pages kept in memory behind this one were made with the old setting
};
{
  // Settings saved before the rename to Mangarove: move them to the new names once.
  const cookies = Object.fromEntries(document.cookie.split("; ").filter(Boolean).map((c) => c.split(/=(.*)/s)));
  for (const [name, value] of Object.entries(cookies)) {
    if (!name.startsWith("yomu_")) continue;
    const key = name.slice(5);
    // The page already shows these settings, so this is no change to reload for.
    const secure = location.protocol === "https:" ? "; secure" : "";
    if (!(`mangarove_${key}` in cookies)) document.cookie = `mangarove_${key}=${value}; path=${COOKIE_PATH}; max-age=31536000; samesite=lax${secure}`;
    document.cookie = `${name}=; path=${COOKIE_PATH}; max-age=0`;
  }
}
{
  // Until version 0.2 the quality was kept here.
  const old = localStorage.getItem("quality");
  if (old) { localStorage.removeItem("quality"); saveSetting("quality", old); }
}

document.addEventListener("click", (e) => {
  const opener = e.target.closest("[data-open]");
  if (opener) {
    document.querySelector("dialog[open]")?.close();
    const dialog = document.getElementById(opener.dataset.open);
    dialog.opener = opener;
    dialog.showModal();
    return;
  }
  const open = e.target.closest("dialog[open]");
  if (open && (e.target === open || e.target.closest("[data-close]"))) {
    open.close(); // the dialog itself is only hit when its backdrop is clicked
  }
});

// A closed dialog gives the focus back to what opened it, also when one dialog opened another.
{
  const showModal = HTMLDialogElement.prototype.showModal;
  HTMLDialogElement.prototype.showModal = function () {
    const from = document.activeElement;
    this.focusBack = from?.closest?.("dialog")?.focusBack ?? from;
    showModal.call(this);
    // The filters, the order and menus: under their button, or over one low in the window.
    if (!("under" in this.dataset)) return;
    const { left, top: above, bottom } = (this.opener ?? document.querySelector(`[data-open=${this.id}]`)).getBoundingClientRect();
    this.style.maxHeight = "";
    const isLow = innerHeight - bottom < 200;
    const top = Math.max(8, isLow ? above - 8 - this.offsetHeight : Math.min(bottom + 8, innerHeight - 360)), isWide = innerWidth >= 640;
    this.style.margin = isWide ? `${top}px auto auto ${Math.min(left, innerWidth - this.offsetWidth - 12)}px` : "";
    this.style.maxHeight = isWide ? `${(isLow ? above - 8 : innerHeight - 12) - top}px` : "";
  };
  document.addEventListener("close", ({ target }) => {
    const to = target.focusBack;
    // After the dialog's own work, which may enable its opener again.
    setTimeout(() => { if (to?.isConnected && !document.querySelector("dialog[open]") && focusLost()) to.focus(); });
  }, true);
}
/** Nothing useful has the focus: the page, a closed dialog, or a disabled button. */
function focusLost() {
  const now = document.activeElement;
  return !now || now === document.body || !!now.closest("dialog:not([open])") || !!now.disabled;
}

/* ---- past the menu, for the keyboard ---- */
document.querySelector("[data-skip]")?.addEventListener("click", (e) => {
  const main = document.querySelector("main");
  if (!main) return;
  e.preventDefault();
  main.tabIndex = -1;
  main.focus();
});

/* ---- the site's own questions, in place of the browser's alert, confirm and prompt ---- */
/** Asks in the dialog #ask. Resolves with true or false; with `field`, the text typed or null. */
function askSite(text, { yes = tx("js-common-ok"), no = tx("js-common-cancel"), field = null, safe = false } = {}) {
  const box = document.getElementById("ask"), asker = pressed;
  const input = document.getElementById("ask-field"), yesButton = document.getElementById("ask-yes"), noButton = document.getElementById("ask-no");
  document.getElementById("ask-text").textContent = text;
  yesButton.textContent = yes;
  noButton.textContent = no ?? "";
  noButton.hidden = no === null;
  input.hidden = field === null;
  input.value = field ?? "";
  box.returnValue = "";
  box.showModal();
  // Something that cannot be undone starts on Cancel, so a stray Enter does no harm.
  if (field !== null) input.select();
  else (safe && no !== null ? noButton : yesButton).focus();
  return new Promise((resolve) => box.addEventListener("close", () => {
    const agreed = box.returnValue === "yes";
    press(asker); // what was agreed to goes on where it was asked for
    resolve(field === null ? agreed : agreed ? input.value : null);
  }, { once: true }));
}
/** In place of the browser's confirm. `yes` names what happens, for example "Delete". */
const sure = (text, yes = tx("js-common-ok")) => askSite(text, { yes, safe: true });
/** In place of the browser's prompt. */
const typed = (text, value = "", yes = tx("js-common-ok")) => askSite(text, { yes, field: value });
/** In place of the browser's alert. */
const notice = (text) => askSite(text, { no: null });

document.getElementById("settings-form")?.addEventListener("change", ({ target }) => {
  if (!target.name) return; // fields with their own handler, such as the accent's own colour
  saveSetting(target.name, target.value);
  if (target.name === "lang") return location.reload(); // the server sends pages in the language
  dispatchEvent(new CustomEvent("setting", { detail: target.name }));
  summarizeGroups();
});
/** What is chosen in each folded group of settings, as src/ui.rs group_summary says it. */
function summarizeGroups() {
  for (const group of document.querySelectorAll("#settings-form details[data-group]")) {
    const shown = [...group.querySelectorAll("fieldset[data-setting]")].filter((field) => getComputedStyle(field).display !== "none"
      || (field.dataset.setting === "width")); // only hidden on phones, and still chosen
    const line = group.querySelector(".group-summary");
    if (line) line.textContent = shown.map((field) => field.querySelector("input:checked, option:checked")?.dataset.summary).filter(Boolean).join(", ");
  }
}

/* ---- the menu: fold the categories, and order or hide places ---- */
const keep = (name, value) => {
  const secure = location.protocol === "https:" ? "; secure" : "";
  document.cookie = `mangarove_${name}=${value}; path=${COOKIE_PATH}; max-age=${value ? 31536000 : 0}; samesite=lax${secure}`;
  markChanged();
};
document.addEventListener("click", (e) => {
  const toggle = e.target.closest("[data-tree]");
  if (!toggle) return;
  const isOpen = toggle.getAttribute("aria-expanded") !== "true";
  toggle.setAttribute("aria-expanded", isOpen);
  document.getElementById(toggle.getAttribute("aria-controls")).hidden = !isOpen;
  keep("tree", isOpen ? "open" : "closed");
});

const order = document.getElementById("sidebar-order");
order?.addEventListener("click", (e) => {
  const button = e.target.closest("[data-step]");
  if (!button) return;
  const item = button.closest("li");
  const other = +button.dataset.step < 0 ? item.previousElementSibling : item.nextElementSibling;
  if (!other) return;
  if (+button.dataset.step < 0) other.before(item); else other.after(item);
  button.focus();
});
document.getElementById("sidebar-save")?.addEventListener("click", () => {
  const places = [...order.children].map((item) => (item.querySelector("input").checked ? "" : "-") + item.dataset.key);
  keep("sidebar", places.join("."));
  location.reload();
});
document.getElementById("sidebar-reset")?.addEventListener("click", () => {
  keep("sidebar", "");
  location.reload();
});

// The page kept for reading without a connection was made with the settings of that moment.
for (const [key, name] of [["theme", "theme"], ["readerbg", "readerBg"]]) {
  const chosen = document.cookie.match(new RegExp(`mangarove_${key}=([a-z]+)`))?.[1];
  if (chosen && document.documentElement.dataset[name] !== chosen) document.documentElement.dataset[name] = chosen;
}

/* ---- the accent colour (src/accent.rs) ---- */
/** The accent's stylesheet as the cookies say: at once on a change, and on a page kept offline. */
function showAccent() {
  const cookie = (name) => document.cookie.match(new RegExp(`mangarove_${name}=([a-z0-9]+)`))?.[1];
  const chosen = cookie("accent") ?? "yellow";
  const key = chosen === "own" ? cookie("accentown") : chosen === "yellow" ? null : chosen;
  document.documentElement.dataset.accent = chosen;
  let sheet = document.getElementById("accent-css");
  if (!key) return sheet?.remove();
  const version = document.querySelector('link[href*="/app.css?v="]')?.getAttribute("href").split("?v=")[1] ?? "";
  const href = at(`/static/accent-${key}.css?v=${version}`);
  if (sheet?.getAttribute("href") === href) return;
  if (!sheet) {
    sheet = Object.assign(document.createElement("link"), { id: "accent-css", rel: "stylesheet" });
    document.head.append(sheet);
  }
  sheet.setAttribute("href", href);
}
showAccent();
addEventListener("setting", ({ detail }) => {
  if (detail !== "accent") return;
  // Your own, before one was picked: the colour the field shows.
  const own = document.getElementById("accent-own");
  if (own && !/mangarove_accentown=/.test(document.cookie)) keep("accentown", own.value.slice(1).toLowerCase());
  showAccent();
});
document.getElementById("accent-own")?.addEventListener("change", ({ target }) => {
  keep("accentown", target.value.slice(1).toLowerCase());
  showAccent();
});

/* ---- a shared screen: blurred covers, and private categories out of sight ---- */
// Blur covers: off, on, or by the menu's switch ("manual"), which is only in the menu then.
function showBlur() {
  const mode = document.cookie.match(/mangarove_blur=([a-z]+)/)?.[1] ?? "off";
  const now = /mangarove_blurnow=on/.test(document.cookie);
  const root = document.documentElement;
  root.dataset.blurMode = mode;
  root.dataset.blur = mode === "on" || (mode === "manual" && now) ? "on" : "off";
  for (const button of document.querySelectorAll("[data-blur-switch]")) {
    button.hidden = mode !== "manual";
    button.setAttribute("aria-pressed", String(now));
  }
}
addEventListener("setting", ({ detail }) => { if (detail === "blur") showBlur(); });
const privacy = (body) => post(at("/api/privacy"), body);
document.addEventListener("click", async (e) => {
  const blur = e.target.closest("[data-blur-switch]");
  if (blur) {
    const on = blur.getAttribute("aria-pressed") !== "true";
    keep("blurnow", on ? "on" : "");
    showBlur();
    return;
  }
  if (e.target.closest("[data-privacy='hide']")) {
    const reply = await privacy({ op: "hide" }).catch(() => null);
    if (!reply?.ok) return notice(tx("js-common-failed"));
    markChanged();
    location.reload();
  }
});
document.getElementById("show-private-form")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  const form = new FormData(e.target);
  const error = document.getElementById("show-private-error");
  const reply = await privacy({ op: "show", pin: form.get("pin") ?? "", minutes: +form.get("minutes") }).catch(() => null);
  if (reply?.ok) {
    markChanged();
    return location.reload();
  }
  error.textContent = reply?.status === 403 ? tx("js-common-pin-wrong") : reply?.status === 429 ? tx("js-common-pin-too-many") : tx("js-common-failed");
  error.hidden = false;
});

/* ---- the warning about a missing login, put away on this device ---- */
document.querySelector("[data-open-ok]")?.addEventListener("click", () => {
  keep("open_ok", "1");
  document.getElementById("open-warning").remove();
});

/* ---- a handle for long pages on a touch screen ---- */
// The browser's scrollbar there is too thin to grab. While a long page scrolls, a handle shows at
// the right edge to drag. Screen readers and keys scroll as before, so it is hidden from them.
if (matchMedia("(pointer: coarse)").matches) {
  const handle = document.createElement("div");
  handle.className = "scroll-handle";
  handle.setAttribute("aria-hidden", "true");
  handle.append(document.createElement("span"));
  document.body.append(handle);
  const page = document.documentElement;
  let hiding = 0;
  let grab = null; // where on the handle the finger is, while dragging
  const room = () => page.scrollHeight - innerHeight;
  // From under the top edge to above the menu bar at the bottom, when there is one.
  const track = () => {
    const bar = document.querySelector("nav.fixed.bottom-0");
    const below = bar && getComputedStyle(bar).display !== "none" ? innerHeight - bar.getBoundingClientRect().top : 0;
    return [8, innerHeight - below - 8 - handle.offsetHeight];
  };
  const place = () => {
    const [top, end] = track();
    handle.style.transform = `translateY(${top + (end - top) * Math.min(1, scrollY / Math.max(1, room()))}px)`;
  };
  const hideSoon = () => {
    clearTimeout(hiding);
    hiding = setTimeout(() => { if (!grab) handle.classList.remove("shown"); }, 1500);
  };
  addEventListener("scroll", () => {
    if (room() < innerHeight * 3) return; // short pages are quick to scroll by hand
    place();
    handle.classList.add("shown");
    hideSoon();
  }, { passive: true });
  handle.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    handle.setPointerCapture(e.pointerId);
    grab = e.clientY - handle.getBoundingClientRect().top;
    handle.classList.add("dragging");
  });
  handle.addEventListener("pointermove", (e) => {
    if (grab === null) return;
    const [top, end] = track();
    const at = Math.min(end, Math.max(top, e.clientY - grab));
    scrollTo({ top: ((at - top) / Math.max(1, end - top)) * room(), behavior: "instant" });
  });
  const release = () => {
    grab = null;
    handle.classList.remove("dragging");
    hideSoon();
  };
  handle.addEventListener("pointerup", release);
  handle.addEventListener("pointercancel", release);
}

/* ---- finished titles: into their category, or left where they are (src/pages/finished.rs) ---- */
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-finished]");
  if (!button) return;
  const ticked = () => [...button.closest("dialog").querySelectorAll("input:checked")].map((box) => box.value);
  const ids = (button.dataset.ids?.split(",") ?? ticked()).map(Number);
  if (!ids.length) return;
  button.disabled = true;
  try {
    await send(at("/api/finished"), { op: button.dataset.finished, ids });
    if (!button.dataset.done) return location.reload();
    button.replaceWith(Object.assign(document.createElement("p"), { className: "text-sm text-muted", role: "status", textContent: button.dataset.done }));
  } catch (error) {
    button.disabled = false;
    notice(error.said || tx("js-common-failed"));
  }
});
