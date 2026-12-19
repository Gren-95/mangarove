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

/* ---- whether sources answer ---- */
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-sources-check]");
  if (!button) return;
  button.disabled = true;
  button.textContent = "Checking…";
  try {
    await send(at("/api/sources/check"), { source: button.dataset.sourcesCheck || null });
    // Wait for the round, then show the new dots.
    for (;;) {
      await new Promise((resolve) => setTimeout(resolve, 1500));
      const reply = await fetch(at("/api/sources/status"));
      if (reply.ok && (await reply.text()) === "0") return location.reload();
    }
  } catch {
    notice("That did not work. Please try again.");
    button.disabled = false;
  }
});

/* ---- saved searches: kept in Suwayomi, for every device ---- */
actions.searchSave = async (button) => {
  const name = await typed("Save this search as:", button.dataset.name || document.title, "Save");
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
