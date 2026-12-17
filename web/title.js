"use strict";
// The page of a title: chapters, their menu and list, categories and tags.
/** Every chapter row in reading order, whatever the list shows and in which order. */
const readingOrder = () => [...document.querySelectorAll(".chapter")].sort((a, b) => a.dataset.order - b.dataset.order);

actions.toggle = async (button, row) => {
  const read = !("read" in row.dataset);
  await change([+row.dataset.id], read ? "read" : "unread");
  row.toggleAttribute("data-read", read);
};
actions.downloadNext = async (button) => {
  const rows = readingOrder().filter((r) => !("read" in r.dataset) && !("saved" in r.dataset));
  const ids = rows.slice(0, +button.dataset.downloadNext).map((r) => +r.dataset.id);
  if (ids.length) await change(ids, "download");
  location.href = "/downloads";
  return "keep";
};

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
