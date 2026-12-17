"use strict";
const send = (url, body) =>
  fetch(url, { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) })
    .then((reply) => { if (!reply.ok) throw new Error(reply.status); markChanged(); });
const change = (ids, action) => send("/api/chapters", { ids, action });

const category = (body) => send("/api/category", body);

/** Every chapter row in reading order, whatever the list shows and in which order. */
const readingOrder = () => [...document.querySelectorAll(".chapter")].sort((a, b) => a.dataset.order - b.dataset.order);

// The words as typed, in that order; the last one may be unfinished. Keep in step with src/search.rs.
const searchKey = (text) =>
  text.normalize("NFKD").replace(/\p{M}|['\u2019`]/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();

const filter = document.getElementById("filter");
if (filter) {
  const cards = [...document.querySelectorAll(".card")];
  const apply = () => {
    const search = searchKey(filter.value);
    const isUnspaced = /[\u2E80-\u{10FFFF}]/u.test(search);
    let shown = 0;
    for (const card of cards) {
      card.hidden = !(isUnspaced ? card.dataset.title.includes(search) : ` ${card.dataset.title}`.includes(search && ` ${search}`));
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
  if (!button || button.closest("dialog, #automation, #device") || button.dataset.open || "menu" in button.dataset || "pickIcon" in button.dataset || button.dataset.extensions) return;
  if ("reload" in button.dataset) return location.reload();
  const row = button.closest("[data-id]");
  button.disabled = true;
  try {
    if (button.dataset.toggle) {
      const read = !("read" in row.dataset);
      await change([+row.dataset.id], read ? "read" : "unread");
      row.toggleAttribute("data-read", read);
    } else if (button.dataset.downloadNext) {
      const rows = readingOrder().filter((r) => !("read" in r.dataset) && !("saved" in r.dataset));
      const ids = rows.slice(0, +button.dataset.downloadNext).map((r) => +r.dataset.id);
      if (ids.length) await change(ids, "download");
      location.href = "/downloads";
    } else if (button.dataset.moveFrom) {
      await send("/api/move", { from: +button.dataset.moveFrom, to: +button.dataset.moveTo });
      return location.replace(`/m/${button.dataset.moveTo}`);
    } else if (button.dataset.mangaDo) {
      if (!button.dataset.confirm || confirm(button.dataset.confirm)) {
        await send("/api/manga", { id: +row.dataset.id, action: button.dataset.mangaDo });
        return button.dataset.after ? location.assign(button.dataset.after) : location.reload();
      }
    } else if (button.dataset.prune) {
      if (confirm(button.dataset.confirm)) {
        await send("/api/prune", { manga: row ? +row.dataset.id : null, all: button.dataset.prune === "all" });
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

/* ---- updating sources ---- */
// Browse polls the panel while updates run; the failure page of a chapter tries again afterwards.
async function pollExtensions(thenReload) {
  for (;;) {
    await new Promise((resolve) => setTimeout(resolve, 1500));
    try {
      const reply = await fetch("/browse/extensions");
      if (!reply.ok) continue;
      const html = await reply.text();
      const panel = document.getElementById("extensions");
      if (panel) panel.innerHTML = html;
      if (!html.includes("data-busy")) return thenReload ? location.reload() : undefined;
    } catch { /* the next round tries again */ }
  }
}
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-extensions]");
  if (!button) return;
  button.disabled = true;
  const op = button.dataset.extensions;
  try {
    await send("/api/extensions", op === "look" ? { op } : { op, ids: button.dataset.pkg ? [button.dataset.pkg] : null });
    if (op === "look") {
      const reply = await fetch("/browse/extensions");
      if (reply.ok) document.getElementById("extensions").innerHTML = await reply.text();
    } else {
      if ("thenReload" in button.dataset) button.textContent = "Updating…";
      pollExtensions("thenReload" in button.dataset);
    }
  } catch {
    button.disabled = false;
    alert("That did not work. Please try again.");
  }
});
if (document.querySelector("#extensions [data-busy]")) pollExtensions(false);

/* ---- icons of categories ---- */
const iconPicker = document.getElementById("icon-picker");
let iconRow = null;
document.addEventListener("click", (e) => {
  const opener = e.target.closest("[data-pick-icon]");
  if (!opener) return;
  iconRow = opener.closest("[data-id]");
  document.getElementById("icon-picker-title").textContent = `Icon for ${iconRow.dataset.name}`;
  for (const choice of iconPicker.querySelectorAll("[data-icon]")) {
    choice.setAttribute("aria-pressed", choice.dataset.icon !== "" && choice.dataset.icon === iconRow.dataset.icon);
  }
  iconPicker.showModal();
});
iconPicker?.addEventListener("click", async (e) => {
  const choice = e.target.closest("[data-icon]");
  if (!choice) return;
  iconPicker.close();
  try {
    await category({ op: "icon", id: +iconRow.dataset.id, icon: choice.dataset.icon });
    location.reload();
  } catch {
    alert("That did not work. Please try again.");
  }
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
  let done = 0, withResults = 0, failed = 0, hidden = 0;
  const report = () => {
    const state = done < total ? `Searched ${done} of ${total} sources` : withResults ? `Found in ${withResults} of ${total} sources` : hidden ? "No exact match" : "Nothing found. Try fewer words.";
    const extra = [hidden && `${hidden} looser ${hidden === 1 ? "result is" : "results are"} under All results`, failed && `${failed} did not answer`].filter(Boolean);
    document.getElementById("search-state").textContent = done === total ? [state, ...extra].join(". ") : state;
  };
  const work = async () => {
    for (let section; (section = waiting.shift());) {
      try {
        const reply = await fetch(section.dataset.part);
        if (!reply.ok) throw new Error(reply.status);
        hidden += +reply.headers.get("x-hidden");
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

/* ---- chapter menu ---- */
const chapterMenu = document.getElementById("chapter-menu");
const FLAGS = { bookmark: ["data-marked", true], unbookmark: ["data-marked", false], delete: ["data-saved", false] };
let chapterRow = null;
document.addEventListener("click", (e) => {
  const opener = e.target.closest("[data-menu]");
  if (!opener) return;
  chapterRow = opener.closest(".chapter");
  for (const flag of ["data-marked", "data-saved", "data-device"]) chapterMenu.toggleAttribute(flag, chapterRow.hasAttribute(flag));
  document.getElementById("chapter-menu-title").textContent = chapterRow.dataset.name;
  chapterMenu.showModal();
});
document.getElementById("chapter-actions")?.addEventListener("click", async (e) => {
  const act = e.target.closest("[data-act]")?.dataset.act;
  if (!act) return;
  const row = chapterRow;
  chapterMenu.close();
  try {
    if (act === "drop") {
      await dropChapters([row.dataset.id]);
    } else if (act === "keep") {
      await keepChapters([row.dataset.id]);
    } else if (act === "keep-5") {
      const rows = readingOrder();
      const from = rows.indexOf(row);
      await keepChapters(rows.slice(from, from + 5).map((r) => r.dataset.id));
    } else if (act === "read-before") {
      const rows = readingOrder();
      const earlier = rows.slice(0, rows.indexOf(row)).filter((r) => !("read" in r.dataset));
      if (!earlier.length) return;
      await change(earlier.map((r) => +r.dataset.id), "read");
      for (const r of earlier) r.setAttribute("data-read", "");
    } else {
      await change([+row.dataset.id], act);
      if (FLAGS[act]) row.toggleAttribute(...FLAGS[act]);
    }
  } catch {
    alert("That did not work. Please try again.");
  }
});

/* ---- tags of a title ---- */
document.querySelector("[data-all-tags]")?.addEventListener("click", (e) => {
  for (const tag of document.querySelectorAll("#tags [hidden]")) tag.hidden = false;
  e.currentTarget.remove();
});

/* ---- chapter list: the device filter and jumps ---- */
const chapterList = document.getElementById("chapters");
if (chapterList) {
  // Only this browser knows what it keeps, so that filter is applied here.
  const applyDeviceFilter = () => {
    const wanted = chapterList.dataset.deviceFilter;
    if (!wanted) return;
    for (const row of chapterList.children) {
      if (row.dataset.serverHidden === undefined) row.dataset.serverHidden = row.hidden ? "1" : "";
      const kept = "device" in row.dataset;
      row.hidden = row.dataset.serverHidden === "1" || (wanted === "only" ? !kept : kept);
    }
    const shown = [...chapterList.children].filter((row) => !row.hidden).length;
    document.getElementById("chapters-none").hidden = shown > 0;
  };
  addEventListener("device", applyDeviceFilter);
  applyDeviceFilter();

  const jumpTo = (row) => {
    if (!row) return alert("There is no such chapter here.");
    row.hidden = false;
    row.scrollIntoView({ block: "center" });
    row.classList.remove("flash");
    void row.offsetWidth; // start the highlight again
    row.classList.add("flash");
    row.querySelector("a")?.focus({ preventScroll: true });
  };
  document.querySelector("[data-jump=stopped]")?.addEventListener("click", () => {
    jumpTo(chapterList.querySelector("[data-next]") ?? readingOrder().at(-1));
  });
  document.querySelector("form[data-jump=number]")?.addEventListener("submit", (e) => {
    e.preventDefault();
    const wanted = parseFloat(e.target.elements.n.value);
    if (Number.isNaN(wanted)) return;
    // The exact number, else the first one after it.
    const rows = readingOrder().filter((row) => +row.dataset.number >= 0).sort((a, b) => a.dataset.number - b.dataset.number);
    jumpTo(rows.find((row) => +row.dataset.number === wanted) ?? rows.find((row) => +row.dataset.number > wanted));
  });
}

/* ---- source filters ---- */
const filterForm = document.getElementById("filter-form");
if (filterForm) {
  const list = document.getElementById("filter-list");
  let isLoaded = false;
  document.addEventListener("click", async (e) => {
    if (isLoaded || !e.target.closest("[data-open=filters]")) return;
    try {
      const reply = await fetch(filterForm.dataset.source + location.search);
      if (!reply.ok) throw new Error(reply.status);
      list.innerHTML = (await reply.text()) || "<p>This source has no filters.</p>";
      isLoaded = true;
    } catch {
      list.textContent = "The filters did not load. Close this and try again.";
    }
  });
  list.addEventListener("click", (e) => {
    const button = e.target.closest(".cycle");
    if (!button) return;
    button.dataset.state = (+button.dataset.state + 1) % +button.dataset.states;
    button.querySelector("input").value = button.dataset.state;
  });
  // Only filters that were changed belong in the address.
  filterForm.addEventListener("submit", () => {
    for (const field of filterForm.querySelectorAll("[data-default]")) field.disabled = field.value === field.dataset.default;
  });
  addEventListener("pageshow", () => { for (const field of filterForm.querySelectorAll(":disabled")) field.disabled = false; });
}

/* ---- automation ---- */
const automation = document.getElementById("automation");
if (automation) {
  const state = document.getElementById("automation-state");
  const attempt = async (request, done) => {
    state.textContent = "";
    try { await request; state.textContent = done; } catch { state.textContent = "That did not work. Please try again."; }
  };
  automation.addEventListener("submit", (e) => e.preventDefault());
  automation.addEventListener("change", () => {
    const form = new FormData(automation);
    // A time that is being typed is not whole yet; the next change sends it.
    if (!automation.checkValidity()) return;
    attempt(send("/api/automation", {
      ahead: +form.get("ahead"), clean: !!form.get("clean"), notify: !!form.get("notify"), categories: form.getAll("categories").map(Number),
      quiet: !!form.get("quiet"), quiet_from: form.get("quiet_from") ?? "", quiet_to: form.get("quiet_to") ?? "",
    }), "Saved");
  });
  document.getElementById("test-message")?.addEventListener("click", () => attempt(send("/api/automation/test", {}), "Sent. Check Telegram."));
}
