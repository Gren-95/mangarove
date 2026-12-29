"use strict";
// Finding anything by name (src/pages/find.rs): loaded the first time it is asked for (web/nav.js).
{
  const box = document.getElementById("find"), field = document.getElementById("find-text"), list = document.getElementById("find-list");
  const MOST = 8;
  // As the library searches: the words as typed, the last one maybe unfinished.
  const keyOf = (text) => text.normalize("NFKD").replace(/\p{M}|['\u2019`]/gu, "").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();
  let all = [], chosen = 0;
  const lines = () => [...list.querySelectorAll("[role=option]")];
  const choose = (index) => {
    const options = lines();
    chosen = (index + options.length) % (options.length || 1);
    options.forEach((option, i) => option.setAttribute("aria-selected", String(i === chosen)));
    options[chosen]?.scrollIntoView({ block: "nearest" });
    field.setAttribute("aria-activedescendant", options[chosen]?.id ?? "");
  };
  const line = ({ name, to, id, in: page }, index) => {
    const item = document.createElement("li"), link = document.createElement("a"), words = document.createElement("span");
    item.id = `find-${index}`;
    item.setAttribute("role", "option");
    item.className = "rounded-md aria-selected:bg-raised";
    link.href = at(to);
    link.tabIndex = -1;
    link.className = "flex min-h-11 items-center gap-3 px-3 py-1 text-sm";
    if (id) {
      const cover = Object.assign(document.createElement("img"), { src: at(`/cover/${id}`), alt: "", width: 320, height: 480, className: "h-auto w-7 rounded-xs" });
      link.append(cover);
    }
    words.className = "min-w-0 flex-1 truncate";
    words.textContent = name;
    link.append(words);
    if (page) link.append(Object.assign(document.createElement("span"), { className: "text-xs text-muted", textContent: page }));
    item.append(link);
    return item;
  };
  const show = () => {
    const text = field.value.trim(), key = keyOf(text);
    const isUnspaced = /[\u2E80-\u{10FFFF}]/u.test(key);
    // Names that begin with it first; places and settings come before titles in the list.
    const rank = (entry) => (entry.key.startsWith(key) ? 0 : (isUnspaced ? entry.key.includes(key) : ` ${entry.key}`.includes(` ${key}`)) ? 1 : 2);
    const found = key ? all.map((entry) => [rank(entry), entry]).filter(([r]) => r < 2).sort(([a], [b]) => a - b).map(([, entry]) => entry) : all.filter((entry) => !entry.id && !entry.in);
    const shown = key ? found.slice(0, MOST) : found;
    if (text) shown.push({ name: tx("js-common-find-sources", { text }), to: `/browse?q=${encodeURIComponent(text)}` });
    list.replaceChildren(...shown.map(line));
    choose(0);
  };
  field.addEventListener("input", show);
  field.addEventListener("keydown", (e) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) { e.preventDefault(); choose(chosen + step); }
    if (e.key === "Enter" && !e.isComposing) { e.preventDefault(); lines()[chosen]?.firstChild.click(); }
  });
  list.addEventListener("pointermove", (e) => {
    const index = lines().indexOf(e.target.closest("[role=option]"));
    if (index >= 0 && index !== chosen) choose(index);
  });
  // A part of Settings chosen on Settings itself: the page stays.
  list.addEventListener("click", (e) => { if (e.target.closest("a")) box.close(); });

  window.openFind = async () => {
    if (box.open) return box.close();
    document.querySelector("dialog[open]")?.close();
    field.value = "";
    box.showModal();
    field.focus();
    show();
    try {
      const reply = await fetch(at("/api/find"));
      if (!reply.ok) throw new Error(reply.status);
      all = (await reply.json()).map((entry) => ({ ...entry, key: keyOf(entry.name) }));
      show();
    } catch { notice(tx("js-common-failed")); }
  };
  openFind();
}
