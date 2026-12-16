"use strict";
const send = (url, body) =>
  fetch(url, { method: "POST", headers: { "content-type": "application/json", "x-yomu": "1" }, body: JSON.stringify(body) })
    .then((reply) => { if (!reply.ok) throw new Error(reply.status); markChanged(); });
const change = (ids, action) => send("/api/chapters", { ids, action });

const category = (body) => send("/api/category", body);

const filter = document.getElementById("filter");
if (filter) {
  const cards = [...document.querySelectorAll(".card")];
  const apply = () => {
    const words = filter.value.toLowerCase().split(/\s+/).filter(Boolean);
    let shown = 0;
    for (const card of cards) {
      card.hidden = !words.every((word) => card.dataset.title.includes(word));
      if (!card.hidden) shown++;
    }
    document.getElementById("none").hidden = shown > 0;
  };
  // Keep the search in the address, and in the category and sort links.
  const remember = () => {
    const text = filter.value.trim();
    const update = (address) => {
      const url = new URL(address, location.origin);
      if (text) url.searchParams.set("q", text); else url.searchParams.delete("q");
      return url.pathname + url.search;
    };
    history.replaceState(history.state, "", update(location.href));
    for (const link of document.querySelectorAll('nav a[href^="/?"]')) link.setAttribute("href", update(link.href));
    for (const option of document.querySelectorAll("[data-go] option")) option.value = update(option.value);
  };
  filter.addEventListener("input", () => { apply(); remember(); });
  addEventListener("keydown", (e) => {
    if (e.key === "/" && e.target !== filter && !document.querySelector("dialog[open]")) { e.preventDefault(); filter.focus(); }
  });
}

document.addEventListener("click", async (e) => {
  const button = e.target.closest("button");
  if (!button || button.closest("dialog") || button.dataset.open) return;
  if ("reload" in button.dataset) return location.reload();
  const row = button.closest("[data-id]");
  button.disabled = true;
  try {
    if (button.dataset.toggle) {
      const read = !("read" in row.dataset);
      await change([+row.dataset.id], read ? "read" : "unread");
      row.toggleAttribute("data-read", read);
    } else if (button.dataset.downloadNext) {
      const rows = [...document.querySelectorAll(".chapter:not([data-read]):not([data-saved])")].reverse();
      const ids = rows.slice(0, +button.dataset.downloadNext).map((r) => +r.dataset.id);
      if (ids.length) await change(ids, "download");
      location.href = "/downloads";
    } else if (button.dataset.mangaDo) {
      if (!button.dataset.confirm || confirm(button.dataset.confirm)) {
        await send("/api/manga", { id: +row.dataset.id, action: button.dataset.mangaDo });
        return location.reload();
      }
    } else if (button.dataset.check) {
      await send("/api/check", { run: button.dataset.check === "run" });
      return void setTimeout(pollCheck, 500);
    } else if (button.dataset.move) {
      await category({ op: "move", id: +row.dataset.id, position: +button.dataset.move });
      return location.reload();
    } else if ("rename" in button.dataset) {
      const name = prompt("New name", row.dataset.name)?.trim();
      if (name && name !== row.dataset.name) {
        await category({ op: "rename", id: +row.dataset.id, name });
        return location.reload();
      }
    } else if ("remove" in button.dataset) {
      if (confirm(`Delete "${row.dataset.name}"? Its titles stay in your library.`)) {
        await category({ op: "delete", id: +row.dataset.id });
        return location.reload();
      }
    } else if (button.dataset.do) {
      await change([+row.dataset.id], button.dataset.do);
      if (button.dataset.do === "cancel") row.remove();
      if (button.dataset.do === "delete") row.removeAttribute("data-saved");
      if (button.dataset.do === "download") return; // stays disabled: it is queued
    }
  } catch {
    alert("That did not work. Please try again.");
  }
  button.disabled = false;
});

const queue = document.querySelector("[data-poll]");
if (queue) {
  setInterval(async () => {
    if (document.hidden) return;
    try {
      const reply = await fetch(queue.dataset.poll);
      if (reply.ok) queue.innerHTML = await reply.text();
    } catch { /* the next poll retries */ }
  }, 2000);
}

document.getElementById("new-category")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    await category({ op: "create", name: e.target.elements.name.value });
    location.reload();
  } catch {
    alert("That did not work. Please try again.");
  }
});

const chosen = document.getElementById("categories");
chosen?.addEventListener("change", async ({ target }) => {
  target.disabled = true;
  try {
    await category({ op: "assign", manga: +chosen.dataset.manga, id: +target.value, on: target.checked });
  } catch {
    target.checked = !target.checked;
    alert("That did not work. Please try again.");
  }
  target.disabled = false;
});

/* ---- check for new chapters ---- */
const checking = document.getElementById("check");
let wasRunning = false;
async function pollCheck() {
  let running = wasRunning;
  try {
    const reply = await fetch("/updates/status");
    if (reply.ok) {
      checking.innerHTML = await reply.text();
      running = !!checking.querySelector("[data-running]");
    }
  } catch { /* the next poll retries */ }
  if (wasRunning && !running) return location.reload();
  wasRunning = running;
  if (running) setTimeout(pollCheck, 1500);
}
if (checking?.querySelector("[data-running]")) pollCheck();

/* ---- menus that open an address ---- */
for (const menu of document.querySelectorAll("[data-go]")) menu.addEventListener("change", () => location.replace(menu.value));
addEventListener("pageshow", () => {
  // A page restored from memory still shows the choice that led away from it.
  for (const menu of document.querySelectorAll("[data-go]")) {
    menu.selectedIndex = Math.max(0, [...menu.options].findIndex((option) => option.defaultSelected));
  }
});

/* ---- search through all sources ---- */
const SEARCHES_AT_ONCE = 3; // sources behind a browser check are slow and heavy for the server
const found = document.getElementById("search-results");
if (found) {
  const waiting = [...found.children];
  const total = waiting.length;
  let done = 0, withResults = 0, failed = 0;
  const report = () => {
    const state = done < total ? `Searched ${done} of ${total} sources` : withResults ? `Found in ${withResults} of ${total} sources` : "Nothing found. Try fewer words.";
    document.getElementById("search-state").textContent = failed && done === total ? `${state}. ${failed} did not answer.` : state;
  };
  const work = async () => {
    for (let section; (section = waiting.shift());) {
      try {
        const reply = await fetch(section.dataset.part);
        if (!reply.ok) throw new Error(reply.status);
        section.innerHTML = await reply.text();
        section.hidden = !section.firstElementChild;
        if (!section.hidden) withResults++;
      } catch { failed++; }
      done++;
      report();
    }
  };
  for (let i = 0; i < SEARCHES_AT_ONCE; i++) work();
}
