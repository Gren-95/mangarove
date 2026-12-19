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

actions.move = async (button, row) => {
  await category({ op: "move", id: +row.dataset.id, position: +button.dataset.move });
  location.reload();
  return "keep";
};
actions.rename = async (button, row) => {
  const name = (await typed(tx("js-lists-category-new-name", { name: row.dataset.name }), row.dataset.name, tx("js-lists-category-rename")))?.trim();
  if (!name || name === row.dataset.name) return;
  await category({ op: "rename", id: +row.dataset.id, name });
  location.reload();
  return "keep";
};
actions.private = async (button, row) => {
  await category({ op: "private", id: +row.dataset.id, on: button.getAttribute("aria-pressed") !== "true" });
  markChanged(); // pages kept in memory showed the titles
  location.reload();
  return "keep";
};
actions.remove = async (button, row) => {
  if (!(await sure(tx("js-lists-category-delete-sure", { name: row.dataset.name }), tx("js-lists-category-delete")))) return;
  await category({ op: "delete", id: +row.dataset.id });
  location.reload();
  return "keep";
};

/* ---- icons of categories ---- */
const iconPicker = document.getElementById("icon-picker");
let iconRow = null;
document.addEventListener("click", (e) => {
  const opener = e.target.closest("[data-pick-icon]");
  if (!opener) return;
  iconRow = opener.closest("[data-id]");
  document.getElementById("icon-picker-title").textContent = tx("js-lists-category-icon-for", { name: iconRow.dataset.name });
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
    notice(tx("js-lists-failed"));
  }
});
