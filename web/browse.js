"use strict";
// Browsing sources: one search through all of them, and the filters of one.
/* ---- search through all sources ---- */
const SEARCHES_AT_ONCE = 3; // sources behind a browser check are slow and heavy for the server
const found = document.getElementById("search-results");
if (found) {
  // Sources only for adults are not even asked while they are left out.
  const isLeftOut = (section) => section.hasAttribute("data-mature") && localStorage.getItem("browse-hide-mature") === "on";
  const waiting = [...found.children].filter((section) => !isLeftOut(section));
  let later = [...found.children].filter(isLeftOut), total = waiting.length;
  let done = 0, withResults = 0, failed = 0, hidden = 0;
  const report = () => {
    const state = done < total ? tx("js-browse-searched", { done, total }) : withResults ? tx("js-browse-found-in", { count: withResults, total }) : hidden ? tx("js-browse-no-exact") : tx("js-browse-nothing");
    const extra = [hidden && tx("js-browse-looser", { count: hidden }), failed && tx("js-browse-no-answer", { count: failed })].filter(Boolean);
    const line = document.getElementById("search-state");
    line.lastChild.textContent = done === total ? [state, ...extra].join(". ") : state;
    if (done === total) line.querySelector(".spinner")?.remove();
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
  if (!total) report();
  document.addEventListener("browse-filtered", () => {
    const back = later.filter((section) => !isLeftOut(section));
    if (!back.length) return;
    later = [];
    total += back.length;
    waiting.push(...back);
    report();
    for (let i = 0; i < SEARCHES_AT_ONCE; i++) work();
  });
}

/* ---- the latest of every source: each row is asked for when it is scrolled to ---- */
const rows = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) {
    if (!isIntersecting) continue;
    rows.unobserve(target);
    fetch(target.dataset.latest).then(async (reply) => {
      if (!reply.ok) throw new Error(reply.status);
      target.innerHTML = await reply.text();
    }).catch(() => { target.lastElementChild.textContent = tx("js-browse-failed"); });
  }
}, { rootMargin: "300px 0px" });
document.querySelectorAll("[data-latest]").forEach((row) => rows.observe(row));

/* ---- one source: its results fill in when the source answers (src/pages/browse.rs) ---- */
// Then the next page comes in as they are scrolled to. Coming back from a title loads as many pages
// again, from what the server keeps, and scrolls to where it was.
const resultsBox = document.getElementById("results");
if (resultsBox) {
  const BURST = 8; // pages loaded on their own in a row while a filter hides what came
  const placeKey = `browse-place:${location.pathname}${location.search}`;
  let pages = 1, loading = false, burst = 0, restoring = false;
  const grid = () => resultsBox.querySelector(".grid-covers");
  const more = () => resultsBox.querySelector("[data-more]");
  const near = (element) => element.getBoundingClientRect().top < innerHeight + 600;
  const visibleCards = () => [...resultsBox.querySelectorAll(".card")].filter((card) => card.offsetParent).length;

  const loadMore = async (link) => {
    if (loading || !link) return;
    loading = true;
    link.firstChild.textContent = tx("js-browse-loading");
    link.setAttribute("aria-busy", "true");
    const before = visibleCards();
    try {
      const reply = await fetch(link.dataset.more);
      if (!reply.ok) throw new Error(reply.status);
      const page = new DOMParser().parseFromString(await reply.text(), "text/html");
      // The source did not answer: the part says so with its Try again (src/pages/browse.rs).
      if (page.querySelector("[data-reload]")) throw new Error("no answer");
      // A list that moved meanwhile (Latest) can give a title again: once is enough.
      const href = (card) => card.querySelector("a").getAttribute("href");
      const shown = new Set([...resultsBox.querySelectorAll(".card")].map(href));
      const cards = [...page.querySelectorAll(".grid-covers > .card")].filter((card) => !shown.has(href(card)));
      grid()?.append(...cards);
      const next = page.querySelector("[data-more]");
      const nav = link.closest("nav");
      if (next) {
        link.replaceWith(next);
      } else {
        const end = document.createElement("p");
        end.className = "text-sm text-muted";
        end.textContent = tx("js-browse-the-end");
        link.replaceWith(end);
      }
      nav?.querySelector("[data-previous]")?.remove();
      pages++;
    } catch {
      link.firstChild.textContent = tx("js-browse-try-again");
      link.removeAttribute("aria-busy");
      loading = false;
      return;
    }
    loading = false;
    // A filter that hides everything that came: on to the next page, but only so many in a row, so a
    // whole source is never asked.
    const next = more();
    if (!next || restoring) return;
    burst = visibleCards() > before ? 0 : burst + 1;
    if (burst >= BURST) return;
    if (near(next)) loadMore(next);
    else watch.observe(next);
  };

  const watch = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      if (entry.isIntersecting) { watch.unobserve(entry.target); loadMore(entry.target); }
    }
  }, { rootMargin: "600px 0px" });
  document.addEventListener("click", (e) => {
    const link = e.target.closest("#results [data-more]");
    if (!link) return;
    e.preventDefault();
    burst = 0;
    loadMore(link);
  });
  // Changing a filter can leave the screen empty: load on if so.
  document.addEventListener("browse-filtered", () => { burst = 0; if (more() && near(more())) loadMore(more()); });

  const start = async () => {
    // Back from a title: as many pages as before, then where it was.
    const place = JSON.parse(sessionStorage.getItem(placeKey) || "null");
    // Loaded again on going back because something had changed (web/nav.js) counts as back too.
    const isReloaded = sessionStorage.getItem("stale-reload") === location.href;
    sessionStorage.removeItem("stale-reload");
    const isBack = isReloaded || performance.getEntriesByType("navigation")[0]?.type === "back_forward";
    if (place && isBack) {
      restoring = true; // those pages, none beyond
      while (pages < place.pages && more()) {
        const had = pages;
        await loadMore(more());
        if (pages === had) break; // the source did not answer: stop here
      }
      restoring = false;
      scrollTo(0, place.y);
    }
    if (more()) watch.observe(more());
  };
  addEventListener("pagehide", () => sessionStorage.setItem(placeKey, JSON.stringify({ pages, y: scrollY })));

  if (resultsBox.dataset.results) {
    (async () => {
      try {
        const reply = await fetch(resultsBox.dataset.results);
        if (!reply.ok) throw new Error(reply.status);
        resultsBox.innerHTML = await reply.text();
        start();
      } catch {
        resultsBox.querySelector("p").textContent = tx("js-browse-failed");
      }
    })();
  } else {
    start();
  }
}

/* ---- a title about to be opened: its details asked of the source already ---- */
// A finger on a cover, or the pointer resting on one, starts what opening it would. Once each.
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

/* ---- what the results show: switches kept on the device (src/pages/browse.rs, result_filters) ---- */
// A press goes on to the switch's next value (data-values; the first means "everything"). The
// page's root says it as data-<name>, which the stylesheet filters by, at once.
{
  const root = document.documentElement;
  const usual = (row) => row.querySelector("input").value;
  const badge = document.querySelector("[data-filter-count]");
  const chips = [...document.querySelectorAll("[data-chip]")];
  const apply = (row, value) => {
    const key = row.dataset.switch;
    root.setAttribute(`data-${key}`, value);
    for (const input of row.querySelectorAll("input")) input.checked = input.value === value;
    for (const chip of chips) if (chip.dataset.chip === key) chip.hidden = chip.value !== value;
    const on = chips.filter((chip) => !chip.hidden).length, all = +(badge?.dataset.filterCount ?? 0) + on;
    document.getElementById("switch-chips").hidden = !on;
    if (!badge) return; // the list of sources has no such button
    badge.textContent = all;
    badge.hidden = !all;
  };
  const choose = (row, value) => {
    localStorage.setItem(`browse-${row.dataset.switch}`, value);
    apply(row, value);
    // Leaving more out can empty the screen: the next page comes in if so.
    document.dispatchEvent(new Event("browse-filtered"));
  };
  for (const row of document.querySelectorAll("[data-switch]")) {
    const kept = localStorage.getItem(`browse-${row.dataset.switch}`);
    apply(row, [...row.querySelectorAll("input")].some((input) => input.value === kept) ? kept : usual(row));
  }
  document.addEventListener("change", ({ target }) => {
    const row = target.closest("[data-switch]");
    if (row) choose(row, target.value);
  });
  document.addEventListener("click", async (e) => {
    const chip = e.target.closest("[data-chip]");
    if (chip) {
      const row = document.querySelector(`[data-switch="${chip.dataset.chip}"]`);
      choose(row, usual(row));
      return;
    }
    const hide = e.target.closest("[data-hide], [data-hide-source]");
    if (!hide) return;
    const source = hide.dataset.hideSource, card = hide.closest(source ? "section" : ".card");
    const change = async (hidden) => {
      await send(at(source ? "/api/browse/hide-source" : "/api/browse/hide"), { id: source || +hide.dataset.hide, title: hide.dataset.title, hidden });
      card.toggleAttribute("data-hidden", hidden);
      hide.setAttribute("aria-pressed", String(hidden));
      document.dispatchEvent(new Event("browse-filtered"));
    };
    try {
      const hidden = hide.getAttribute("aria-pressed") !== "true";
      await change(hidden);
      if (hidden) {
        toast.replaceChildren(source ? tx("js-browse-source-hidden") : tx("js-browse-hidden"));
        const undo = document.createElement("button");
        undo.className = "ml-3 font-semibold text-highlight underline";
        undo.textContent = tx("js-library-undo");
        undo.onclick = () => { toast.replaceChildren(); change(false).catch(() => notice(tx("js-browse-failed"))); };
        toast.append(undo);
        clearToast(8000);
      }
    } catch { notice(tx("js-browse-failed")); }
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
