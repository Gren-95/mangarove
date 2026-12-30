"use strict";
// The library: searching while typing, kept in the address.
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
      // The title or a note of one's own.
      const has = (text = "") => isUnspaced ? text.includes(search) : ` ${text}`.includes(search && ` ${search}`);
      card.hidden = !(has(card.dataset.title) || (search && has(card.dataset.note)));
      if (!card.hidden) shown++;
    }
    document.getElementById("none").hidden = shown > 0;
    const resume = document.getElementById("resume");
    if (resume) resume.hidden = search !== "";
    // A heading over favourites or the other titles goes with the last of its titles.
    for (const head of document.querySelectorAll("[data-head]")) {
      head.hidden = !cards.some((card) => !card.hidden && card.dataset.group === head.dataset.head);
    }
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
    for (const link of document.querySelectorAll(`:is(nav, dialog, .filter-chips) a[href^="${at("/?")}"]`)) link.setAttribute("href", update(link.href));
  };
  filter.addEventListener("input", () => { apply(); remember(); });
  addEventListener("keydown", (e) => {
    if (e.key === "/" && document.documentElement.dataset.letters !== "off" && e.target !== filter && !document.querySelector("dialog[open]")) { e.preventDefault(); filter.focus(); }
  });
}

document.querySelector("[data-dupes-seen]")?.addEventListener("click", ({ currentTarget: button }) => {
  keep("dupes", button.dataset.dupesSeen);
  document.getElementById("duplicates-note").remove();
});

/* ---- choosing several titles and changing them at once ---- */
const bar = document.getElementById("selection");
if (bar) {
  const grid = document.getElementById("cards");
  const cards = () => [...grid.querySelectorAll(".card")];
  const chosen = () => cards().filter((card) => card.classList.contains("selected"));
  const ids = () => chosen().map((card) => +card.dataset.id);
  let selecting = false, last = null, hold = 0, held = false;

  const mark = (card, on) => {
    card.classList.toggle("selected", on);
    card.querySelector("a").setAttribute("aria-pressed", on);
  };
  const show = () => {
    const n = chosen().length;
    document.getElementById("selection-count").textContent = tx("js-library-selected", { n });
    for (const button of bar.querySelectorAll("[data-needs]")) button.disabled = n === 0;
  };
  function start(first) {
    if (!selecting) {
      selecting = true;
      document.body.classList.add("selecting");
      bar.hidden = false;
      // One step back ends choosing, as Esc does.
      history.pushState({ selecting: true }, "");
      for (const card of cards()) {
        const link = card.querySelector("a");
        link.setAttribute("role", "button");
        link.setAttribute("aria-pressed", "false");
      }
    }
    if (first) {
      mark(first, true);
      last = first;
    }
    show();
  }
  function stop(fromHistory) {
    if (!selecting) return;
    selecting = false;
    document.body.classList.remove("selecting");
    // The bar hides with the focus in it: back to the button that started choosing.
    const hadFocus = bar.contains(document.activeElement) || focusLost();
    bar.hidden = true;
    if (hadFocus) document.getElementById("select-start")?.focus();
    for (const card of cards()) {
      card.classList.remove("selected");
      const link = card.querySelector("a");
      link.removeAttribute("role");
      link.removeAttribute("aria-pressed");
    }
    if (!fromHistory && history.state?.selecting) history.back();
  }
  addEventListener("popstate", () => stop(true));
  addEventListener("keydown", (e) => {
    if (e.key === "Escape" && selecting && !document.querySelector("dialog[open]")) stop(false);
  });
  document.getElementById("select-start").addEventListener("click", () => (selecting ? stop(false) : start()));

  grid.addEventListener("click", (e) => {
    const card = e.target.closest(".card");
    if (!card) return;
    if (held) {
      // The click that ends holding a cover only started choosing.
      e.preventDefault();
      held = false;
      return;
    }
    if (!selecting) return;
    e.preventDefault();
    if (e.shiftKey && last) {
      const shown = cards().filter((c) => !c.hidden);
      const [from, to] = [shown.indexOf(last), shown.indexOf(card)].sort((a, b) => a - b);
      for (const c of shown.slice(from, to + 1)) mark(c, true);
    } else {
      mark(card, !card.classList.contains("selected"));
    }
    last = card;
    show();
  });
  // On phones, holding a cover starts choosing.
  grid.addEventListener("pointerdown", (e) => {
    const card = e.target.closest(".card");
    if (!card || selecting || e.pointerType === "mouse") return;
    hold = setTimeout(() => { held = true; start(card); }, 500);
  });
  for (const type of ["pointerup", "pointercancel", "pointerleave"]) grid.addEventListener(type, () => clearTimeout(hold));
  grid.addEventListener("contextmenu", (e) => { if (held || selecting) e.preventDefault(); });

  /* ---- what can be done with them ---- */
  const change = async (body) => {
    const reply = await post(at("/api/titles"), body, true);
    if (!reply.ok) throw new Error(reply.status);
    markChanged();
    return reply.json();
  };
  /** Keeps only the titles where it did not work selected, and says why. */
  function failures(outcome, verb) {
    if (!outcome.failed.length) return false;
    for (const card of cards()) mark(card, outcome.failed.includes(+card.dataset.id));
    show();
    const values = { count: outcome.failed.length, reason: outcome.reasons[0] };
    const said = {
      changed: () => tx("js-library-not-changed", values),
      refreshed: () => tx("js-library-not-refreshed", values),
      removed: () => tx("js-library-not-removed", values),
      queued: () => tx("js-library-not-queued", values),
    };
    tell(said[verb]());
    return true;
  }
  async function busy(work) {
    for (const button of bar.querySelectorAll("button")) button.disabled = true;
    try {
      await work();
    } catch {
      tell(tx("js-library-failed"));
    }
    for (const button of bar.querySelectorAll("button")) button.disabled = false;
    show();
  }

  bar.addEventListener("click", (e) => {
    const what = e.target.closest("button[data-select]")?.dataset.select;
    const list = ids();
    if (what) e.target.closest("dialog")?.close(); // the menu with the rest
    if (what === "done") return stop(false);
    if (what === "all") {
      for (const card of cards()) if (!card.hidden) mark(card, true);
      return show();
    }
    if (what === "categories") return openCategories();
    if (what === "download") return document.getElementById("select-download").showModal();
    if (what === "read" || what === "unread") {
      const [question, answer] = what === "read"
        ? [tx("js-library-mark-read-question", { count: list.length }), tx("js-library-mark-read")]
        : [tx("js-library-mark-unread-question", { count: list.length }), tx("js-library-mark-unread")];
      return sure(question, answer).then((yes) => yes && busy(async () => { if (!failures(await change({ action: what, ids: list }), "changed")) location.reload(); }));
    }
    if (what === "delete_downloads") {
      return sure(tx("js-library-delete-question", { count: list.length }), tx("js-library-delete")).then((yes) => yes && busy(async () => { if (!failures(await change({ action: what, ids: list }), "changed")) location.reload(); }));
    }
    if (what === "favourite" || what === "unfavourite") {
      return busy(async () => { if (!failures(await change({ action: what, ids: list }), "changed")) location.reload(); });
    }
    if (what === "refresh") return busy(() => refresh(list));
    if (what === "move") return location.assign(at(`/move?titles=${list.join(",")}`));
    if (what === "compare") {
      if (list.length < 2 || list.length > 6) return tell(tx("js-library-compare-count"));
      return location.assign(at(`/duplicates/compare?ids=${list.join(",")}`));
    }
    if (what === "remove") return busy(() => remove(list));
  });

  /** Each title goes to its source, on the server, which goes on when this page is closed; the
   *  menu shows how far it is. */
  async function refresh(list) {
    await startWork({ action: "refresh", ids: list });
    tell(tx("js-library-refreshing", { count: list.length }));
    stop(false);
  }

  async function remove(list) {
    const outcome = await change({ action: "remove", ids: list });
    if (failures(outcome, "removed")) return;
    const gone = chosen();
    for (const card of gone) { mark(card, false); card.hidden = true; }
    show();
    recount();
    tell(tx("js-library-removed", { count: list.length }), true, async () => {
      await change({ action: "add", ids: list });
      for (const card of gone) card.hidden = false;
      recount();
    });
  }

  // Categories: ticked when every selected title has it, half ticked when only some do.
  const categoryDialog = document.getElementById("select-categories");
  const has = (card, category) => card.dataset.cats.split(",").includes(String(category));
  function openCategories() {
    const list = chosen();
    for (const box of categoryDialog.querySelectorAll("[data-category]")) {
      const count = list.filter((card) => has(card, box.dataset.category)).length;
      box.checked = count === list.length;
      box.indeterminate = count > 0 && count < list.length;
    }
    categoryDialog.showModal();
  }
  const setCategory = (cards, category, on) => {
    for (const card of cards) {
      const own = new Set(card.dataset.cats.split(",").filter(Boolean));
      if (on) own.add(String(category)); else own.delete(String(category));
      card.dataset.cats = [...own].join(",");
      // Back in the category in sight, as after Undo.
      if (card.hidden && !categoryDialog.open && isHere(card)) card.hidden = false;
    }
  };
  /** Whether a title belongs in the category this page shows; "0" is those without one. */
  const inSight = new URLSearchParams(location.search).get("cat");
  const isHere = (card) => !inSight || (inSight === "0" ? ["", "0"].includes(card.dataset.cats) : has(card, inSight));
  const leave = () => {
    for (const card of cards()) if (!isHere(card)) { mark(card, false); card.hidden = true; }
    show();
  };
  // Titles moved elsewhere leave once the choice is made, not while more is being ticked.
  categoryDialog.addEventListener("close", leave);
  categoryDialog.addEventListener("change", async ({ target }) => {
    const category = +target.dataset.category, on = target.checked;
    // Only the titles this changes, so Undo puts each back as it was.
    const changing = chosen().filter((card) => has(card, category) !== on);
    const list = changing.map((card) => +card.dataset.id);
    if (!list.length) return;
    target.disabled = true;
    setCategory(changing, category, on); // at once; back again when it did not work
    try {
      const outcome = await change({ action: on ? "add_to_category" : "remove_from_category", ids: list, category });
      if (failures(outcome, "changed")) {
        setCategory(changing.filter((card) => outcome.failed.includes(+card.dataset.id)), category, !on);
      } else {
        recount();
        if (!categoryDialog.open) leave();
        const name = target.closest("label").textContent.trim();
        const values = { count: list.length, name };
        tell(on ? tx("js-library-added-to", values) : tx("js-library-removed-from", values), true, async () => {
          await change({ action: on ? "remove_from_category" : "add_to_category", ids: list, category });
          setCategory(changing, category, !on);
          recount();
        });
      }
    } catch {
      setCategory(changing, category, !on);
      target.checked = !on;
      tell(tx("js-library-failed"));
    }
    target.disabled = false;
  });

  document.getElementById("select-download-form").addEventListener("submit", () => {
    const limit = +new FormData(document.getElementById("select-download-form")).get("limit");
    const list = ids();
    busy(async () => {
      if (!failures(await change({ action: "download", ids: list, limit }), "queued")) { tell(tx("js-library-downloading", { count: list.length })); watchWork(true); }
    });
  });
}
