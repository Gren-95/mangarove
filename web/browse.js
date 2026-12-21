"use strict";
// Browsing sources: one search through all of them, and the filters of one.
/* ---- search through all sources ---- */
const SEARCHES_AT_ONCE = 3; // sources behind a browser check are slow and heavy for the server
const found = document.getElementById("search-results");
if (found) {
  const waiting = [...found.children];
  const total = waiting.length;
  let done = 0, withResults = 0, failed = 0, hidden = 0;
  const report = () => {
    const state = done < total ? tx("js-browse-searched", { done, total }) : withResults ? tx("js-browse-found-in", { count: withResults, total }) : hidden ? tx("js-browse-no-exact") : tx("js-browse-nothing");
    const extra = [hidden && tx("js-browse-looser", { count: hidden }), failed && tx("js-browse-no-answer", { count: failed })].filter(Boolean);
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

/* ---- one source: its results fill in when the source answers (src/pages/browse.rs) ---- */
const results = document.querySelector("#results[data-results]");
if (results) {
  (async () => {
    try {
      const reply = await fetch(results.dataset.results);
      if (!reply.ok) throw new Error(reply.status);
      results.innerHTML = await reply.text();
    } catch {
      results.querySelector("p").textContent = tx("js-browse-failed");
    }
  })();
}

/* ---- a title about to be opened: its details asked of the source already ---- */
// A finger on a cover, or the pointer resting on one, starts what opening it would start (a
// title fresh from a source is asked for its details), so the page is ready sooner. Once each.
{
  const warmed = new Set();
  const warm = (link) => {
    if (!link || warmed.has(link.href)) return;
    warmed.add(link.href);
    fetch(link.href, { priority: "low" }).catch(() => {});
  };
  let resting;
  const cardLink = (e) => e.target.closest?.(".card a[href]");
  document.addEventListener("touchstart", (e) => warm(cardLink(e)), { passive: true });
  document.addEventListener("pointerover", (e) => {
    const link = cardLink(e);
    clearTimeout(resting);
    if (link && e.pointerType === "mouse") resting = setTimeout(() => warm(link), 150);
  });
  document.addEventListener("focusin", (e) => warm(cardLink(e)));
}

/* ---- all titles, those in the library, or those not in it yet ---- */
// The results shown are filtered at once (see the stylesheet); the choice is kept on the device.
{
  const OWNED = "browse-owned";
  const apply = (value) => {
    document.documentElement.dataset.owned = value;
    for (const box of document.querySelectorAll("[data-owned-choice] input")) box.checked = box.value === value;
  };
  const kept = localStorage.getItem(OWNED);
  if (document.querySelector("[data-owned-choice]")) apply(["yes", "no"].includes(kept) ? kept : "all");
  document.addEventListener("change", (e) => {
    if (!e.target.closest("[data-owned-choice]")) return;
    localStorage.setItem(OWNED, e.target.value);
    apply(e.target.value);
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
      list.innerHTML = (await reply.text()) || `<p>${tx("js-browse-no-filters")}</p>`;
      isLoaded = true;
    } catch {
      list.textContent = tx("js-browse-filters-failed");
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

/* ---- whether sources answer ---- */
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-sources-check]");
  if (!button) return;
  button.disabled = true;
  button.textContent = tx("js-browse-checking");
  try {
    await send(at("/api/sources/check"), { source: button.dataset.sourcesCheck || null });
    // Wait for the round, then show the new dots.
    for (;;) {
      await new Promise((resolve) => setTimeout(resolve, 1500));
      const reply = await fetch(at("/api/sources/status"));
      if (reply.ok && (await reply.text()) === "0") return location.reload();
    }
  } catch {
    notice(tx("js-browse-failed"));
    button.disabled = false;
  }
});

/* ---- saved searches: kept in Suwayomi, for every device ---- */
actions.searchSave = async (button) => {
  const name = await typed(tx("js-browse-save-as"), button.dataset.name || document.title, tx("js-browse-save"));
  if (!name?.trim()) return;
  await send(at("/api/searches"), { action: "save", source: button.dataset.searchSave, name: name.trim(), query: location.search });
  location.reload();
  return "keep";
};
actions.searchRemove = async (button) => {
  await send(at("/api/searches"), { action: "remove", id: +button.dataset.searchRemove });
  const list = button.closest("ul");
  button.closest("li").remove();
  if (!list.children.length) (list.closest("section") ?? list).remove();
};
