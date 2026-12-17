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
