"use strict";
// Settings: search through them. A section whose name matches shows whole; otherwise only the
// settings in it that match, and sections without any are left out.
const search = document.getElementById("settings-search");
const words = (text) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
const sections = [...document.querySelectorAll(".settings-section")];
// One setting: a group of choices, a row of the menu, or a paragraph block marked as one.
const units = (section) => [...section.querySelectorAll("fieldset, li[data-key], [data-unit]")];
search?.addEventListener("input", () => {
  const wanted = words(search.value);
  const matches = (text) => { const have = words(text).join(" "); return wanted.every((w) => have.includes(w)); };
  let shown = 0;
  for (const section of sections) {
    const own = units(section);
    const whole = !wanted.length || matches(section.querySelector("h2").textContent);
    let any = whole;
    // Each setting also matches on the heading it is under, such as Telegram.
    let heading = "";
    for (const element of section.querySelectorAll("h2, h3, fieldset, li[data-key], [data-unit]")) {
      if (/^H[23]$/.test(element.tagName) && !element.closest("fieldset, [data-unit]")) { heading = element.textContent; continue; }
      if (!own.includes(element)) continue;
      element.hidden = !whole && !matches(`${element.textContent} ${heading}`);
      if (!element.hidden) any = true;
    }
    // A section without single settings (such as About) is searched as a whole.
    if (!own.length && !whole) any = matches(section.textContent);
    section.hidden = !any;
    if (any) shown++;
  }
  document.getElementById("settings-none").hidden = shown > 0;
});
