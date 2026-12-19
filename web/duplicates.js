"use strict";
// Duplicates: hiding a group that is not one, and keeping one title of a group.
actions.dismiss = async (button) => {
  await send(at("/api/duplicates/dismiss"), { ids: button.dataset.dismiss.split("-").map(Number) });
  const group = button.closest("[data-group]");
  const list = group.parentElement;
  group.remove();
  if (!list.children.length) list.before(Object.assign(document.createElement("p"), { id: "no-duplicates", className: "mt-8 text-muted", textContent: tx("js-duplicates-none") }));
  return "keep";
};
actions.keep = async (button) => {
  const others = button.dataset.others.split(",").map(Number);
  const box = document.getElementById("delete-downloads");
  await send(at("/api/duplicates/keep"), { keep: +button.dataset.keep, others, delete_downloads: !!box?.checked });
  location.replace(at(`/m/${button.dataset.keep}`));
  return "keep";
};
