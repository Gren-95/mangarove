"use strict";
// Going back returns to the page that was left, as it was left.
const store = sessionStorage;
const CHANGED = "changed", LIBRARY = "library";

/** Reading or marking chapters makes the pages behind this one out of date. */
function markChanged() { store.setItem(CHANGED, Date.now()); }

const openedAt = Date.now();
addEventListener("pageshow", (e) => {
  // Restored from memory: reload if needed. A reload keeps the scroll position.
  if (e.persisted && +store.getItem(CHANGED) > openedAt) location.reload();
});

const rememberLibrary = () => { if (location.pathname === "/") store.setItem(LIBRARY, location.pathname + location.search); };
addEventListener("pagehide", rememberLibrary);

document.addEventListener("click", (e) => {
  const link = e.target.closest("a[data-back]");
  if (!link || e.ctrlKey || e.metaKey || e.shiftKey) return;
  const cameFromHere = document.referrer.startsWith(location.origin + "/") && history.length > 1;
  const from = cameFromHere ? new URL(document.referrer).pathname : "";
  const inReader = location.pathname.startsWith("/r/");
  // The reader keeps one history entry, so the entry behind it is always what opened it.
  if (cameFromHere && (inReader || !from.startsWith("/r/"))) {
    e.preventDefault();
    history.back();
  } else if (link.getAttribute("href") === "/") {
    link.href = store.getItem(LIBRARY) || "/";
  }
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
  document.cookie = `yomu_${key}=${value}; path=/; max-age=31536000; samesite=lax${secure}`;
  document.documentElement.dataset[key] = value;
  markChanged(); // pages kept in memory behind this one were made with the old setting
};
{
  // Until version 0.2 the quality was kept here.
  const old = localStorage.getItem("quality");
  if (old) { localStorage.removeItem("quality"); saveSetting("quality", old); }
}

async function fillAbout() {
  const facts = document.getElementById("about-facts");
  try {
    const reply = await fetch(facts.dataset.source);
    if (reply.ok) facts.innerHTML = await reply.text();
  } catch { /* the version stays visible */ }
}

document.addEventListener("click", (e) => {
  const open = document.querySelector("dialog[open]");
  const opener = e.target.closest("[data-open]");
  if (opener) {
    open?.close();
    document.getElementById(opener.dataset.open).showModal();
    if (opener.dataset.open === "about") fillAbout();
  } else if (open && (e.target === open || e.target.closest("[data-close]"))) {
    open.close(); // the dialog itself is only hit when its backdrop is clicked
  }
});

document.getElementById("settings-form").addEventListener("change", ({ target }) => {
  saveSetting(target.name, target.value);
  dispatchEvent(new CustomEvent("setting", { detail: target.name }));
});

/* ---- the menu: fold the categories, and order or hide places ---- */
const keep = (name, value) => {
  const secure = location.protocol === "https:" ? "; secure" : "";
  document.cookie = `yomu_${name}=${value}; path=/; max-age=${value ? 31536000 : 0}; samesite=lax${secure}`;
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
order.addEventListener("click", (e) => {
  const button = e.target.closest("[data-step]");
  if (!button) return;
  const item = button.closest("li");
  const other = +button.dataset.step < 0 ? item.previousElementSibling : item.nextElementSibling;
  if (!other) return;
  if (+button.dataset.step < 0) other.before(item); else other.after(item);
  button.focus();
});
document.getElementById("sidebar-save").addEventListener("click", () => {
  const places = [...order.children].map((item) => (item.querySelector("input").checked ? "" : "-") + item.dataset.key);
  keep("sidebar", places.join("."));
  location.reload();
});
document.getElementById("sidebar-reset").addEventListener("click", () => {
  keep("sidebar", "");
  location.reload();
});
