"use strict";
// Editing categories: adding, ordering, renaming, deleting, and their icons.
document.getElementById("new-category")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    await category({ op: "create", name: e.target.elements.name.value });
    location.reload();
  } catch {
    notice(tx("js-lists-failed"));
  }
});

/* ---- the menu of a category ---- */
const iconPicker = document.getElementById("icon-picker"), categoryMenu = document.getElementById("category-menu");
let categoryRow = null; // whose menu, or icons, are open
document.addEventListener("click", (e) => {
  const row = e.target.closest("[data-open=category-menu]")?.closest("[data-id]");
  if (!row) return;
  categoryRow = row;
  document.getElementById("category-menu-title").textContent = row.dataset.name;
  const isPrivate = row.dataset.private === "true";
  categoryMenu.querySelector("[data-category-do=private]").hidden = isPrivate;
  categoryMenu.querySelector("[data-category-do=open]").hidden = !isPrivate;
  const isShelf = row.dataset.finishedShelf === "true";
  categoryMenu.querySelector("[data-category-do=finished]").hidden = isShelf;
  categoryMenu.querySelector("[data-category-do=unfinished]").hidden = !isShelf;
});
/** Each returns the change to send, or nothing to leave it. */
const categoryChanges = {
  rename: async ({ name }) => {
    const wanted = (await typed(tx("js-lists-category-new-name", { name }), name, tx("js-lists-category-rename")))?.trim();
    return wanted && wanted !== name ? { op: "rename", name: wanted } : null;
  },
  remove: async ({ name }) => (await sure(tx("js-lists-category-delete-sure", { name }), tx("js-lists-category-delete"))) ? { op: "delete" } : null,
  finished: () => ({ op: "finished", on: true }),
  unfinished: () => ({ op: "finished", on: false }),
  private: () => ({ op: "private", on: true }),
  open: () => ({ op: "private", on: false }),
  icon: ({ name, icon }) => {
    document.getElementById("icon-picker-title").textContent = tx("js-lists-category-icon-for", { name });
    for (const choice of iconPicker.querySelectorAll("[data-icon]")) choice.setAttribute("aria-pressed", choice.dataset.icon !== "" && choice.dataset.icon === icon);
    iconPicker.showModal();
  },
};
categoryMenu?.addEventListener("click", async (e) => {
  const what = e.target.closest("[data-category-do]")?.dataset.categoryDo;
  if (!what) return;
  categoryMenu.close();
  categoryRow.querySelector("[data-open]").focus(); // where the next dialog gives the focus back
  try {
    const wanted = await categoryChanges[what](categoryRow.dataset);
    if (!wanted) return;
    await category({ ...wanted, id: +categoryRow.dataset.id });
    location.reload();
  } catch (error) {
    notice(error.said || tx("js-lists-failed"));
  }
});

/* ---- the order: dragged by the handle, or with the arrow keys on it ---- */
const categoryOrder = document.getElementById("category-order");
let orderSent = Promise.resolve(); // one after another, as each counts on the one before
/** Sends where `row` stands now. Private ones out of sight keep their place, as gaps in `places`. */
async function saveOrder(row) {
  const places = [];
  for (const one of categoryOrder.children) places[one.dataset.position - 1] = one;
  const old = Object.keys(places).map(Number), to = old[[...categoryOrder.children].indexOf(row)];
  if (to === row.dataset.position - 1) return;
  places.splice(row.dataset.position - 1, 1);
  places.splice(to, 0, row);
  places.forEach((one, i) => { one.dataset.position = i + 1; });
  document.getElementById("category-moved").textContent = tx("js-lists-category-moved", { name: row.dataset.name, place: to + 1 });
  try {
    await (orderSent = orderSent.then(() => category({ op: "move", id: +row.dataset.id, position: to + 1 })));
  } catch (error) {
    await notice(error.said || tx("js-lists-failed"));
    location.reload();
  }
}
categoryOrder?.addEventListener("pointerdown", (e) => {
  const grip = e.target.closest("[data-grip]");
  if (!grip || e.button) return;
  const row = grip.closest("li");
  let start = e.clientY;
  grip.setPointerCapture(e.pointerId);
  row.toggleAttribute("data-dragging", true);
  const move = ({ clientY }) => {
    // The others step aside; the row itself stays in the page, or the browser would let go of it.
    const next = row.nextElementSibling, before = row.previousElementSibling;
    if (next && clientY - start > next.offsetHeight / 2) { start += next.offsetHeight; row.before(next); }
    else if (before && start - clientY > before.offsetHeight / 2) { start -= before.offsetHeight; row.after(before); }
    row.style.transform = `translateY(${clientY - start}px)`;
  };
  const drop = () => {
    grip.removeEventListener("pointermove", move);
    row.style.transform = "";
    row.toggleAttribute("data-dragging", false);
    saveOrder(row);
  };
  grip.addEventListener("pointermove", move);
  grip.addEventListener("lostpointercapture", drop, { once: true });
});
categoryOrder?.addEventListener("keydown", (e) => {
  const row = e.target.closest("[data-grip]")?.closest("li");
  if (!row || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
  e.preventDefault();
  const other = e.key === "ArrowUp" ? row.previousElementSibling : row.nextElementSibling;
  if (!other) return;
  if (e.key === "ArrowUp") row.after(other); else row.before(other);
  saveOrder(row);
});

/* ---- icons of categories ---- */
iconPicker?.addEventListener("click", async (e) => {
  const choice = e.target.closest("[data-icon]");
  if (!choice) return;
  iconPicker.close();
  try {
    await category({ op: "icon", id: +categoryRow.dataset.id, icon: choice.dataset.icon });
    location.reload();
  } catch {
    notice(tx("js-lists-failed"));
  }
});
