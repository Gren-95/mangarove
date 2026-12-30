"use strict";
{
  const bar = document.querySelector(".title-bar");
  const update = () => bar?.classList.toggle("at-top", scrollY < 12);
  addEventListener("scroll", update, { passive: true });
  update();
}
/* ---- notes between chapters: out of sight until asked for, or kept for this title ---- */
document.addEventListener("click", async (e) => {
  const show = e.target.closest("[data-show]");
  if (show) {
    const list = document.getElementById("chapters");
    const isShown = list.classList.toggle(`${show.dataset.show}-shown`);
    show.setAttribute("aria-expanded", isShown);
    show.textContent = isShown ? tx("js-title-hide-notes") : tx("js-title-show-notes");
    return;
  }
  const keep = e.target.closest("[data-notes-keep]");
  if (keep) {
    keep.disabled = true;
    try {
      await send(at("/api/notes"), { manga: +keep.closest("[data-manga]").dataset.manga, keep: keep.dataset.notesKeep === "1" });
      location.reload();
    } catch {
      keep.disabled = false;
    }
  }
});
// The page of a title: chapters, their menu and list, categories and tags.
/** Every chapter row in reading order, whatever the list shows and in which order. */
// Each chapter once: without the copies of other groups, unless `row`, where it starts, is one.
const readingOrder = (row = null) => [...document.querySelectorAll(".chapter")]
  .filter((r) => r === row || !("copy" in r.dataset || (row && "copy" in row.dataset && r.dataset.number === row.dataset.number)))
  .sort((a, b) => a.dataset.order - b.dataset.order);

actions.toggle = async (button, row) => {
  const read = !("read" in row.dataset);
  await change([+row.dataset.id], read ? "read" : "unread");
  row.toggleAttribute("data-read", read);
  button.setAttribute("aria-pressed", String(read));
  tell(DONE[read ? "read" : "unread"](row.dataset.name));
};
actions.downloadNext = async (button) => {
  const rows = readingOrder().filter((r) => !("read" in r.dataset) && !("saved" in r.dataset));
  const ids = rows.slice(0, +button.dataset.downloadNext).map((r) => +r.dataset.id);
  if (ids.length) await change(ids, "download");
  location.href = at("/downloads");
  return "keep";
};

/* ---- in the library or not, a favourite or not: shown at once, and saved behind it ---- */
const parts = document.querySelectorAll("[data-when]"), star = document.getElementById("favourite");
const showAdded = (isIn) => { for (const part of parts) part.hidden = (part.dataset.when === "in") !== isIn; };
const showStar = (on) => {
  star.setAttribute("aria-pressed", on);
  star.dataset.mangaDo = on ? "unfavourite" : "favourite";
};
const otherwise = actions.mangaDo;
actions.mangaDo = async (button, row) => {
  const action = button.dataset.mangaDo, isAdding = action === "add";
  const show = isAdding || action === "remove" ? showAdded : button === star ? showStar : null;
  if (!show) return otherwise(button, row);
  if (button.dataset.confirm && !(await sure(button.dataset.confirm, button.dataset.yes))) return;
  const on = isAdding || action === "favourite";
  show(on);
  if (show === showAdded) document.querySelector(isAdding ? "[data-manga-do=remove]" : "[data-manga-do=add]").focus({ preventScroll: true });
  // What needs the title in the library waits until it is there.
  const waiting = show === showAdded ? [...parts].filter((part) => part !== button && "disabled" in part) : [];
  for (const part of waiting) part.setAttribute("aria-busy", part.inert = true);
  try {
    await send(at("/api/manga"), { id: +row.dataset.id, action }, true);
    if (show === showAdded) { tell(isAdding ? tx("js-title-added") : tx("js-title-removed")); recount(); }
  } catch (error) {
    show(!on);
    throw error;
  } finally {
    for (const part of waiting) { part.inert = false; part.removeAttribute("aria-busy"); }
  }
};

const chosen = document.getElementById("categories");
const nameCategories = () => {
  const label = document.querySelector("#category .label");
  label.textContent = [...chosen.querySelectorAll(":checked")].map((box) => box.dataset.name).join(", ") || label.dataset.none;
};
chosen?.addEventListener("change", async ({ target }) => {
  nameCategories();
  target.disabled = true; // this one only: the others can be ticked meanwhile
  try {
    await category({ op: "assign", manga: +chosen.dataset.manga, id: +target.value, on: target.checked });
    recount();
  } catch {
    target.checked = !target.checked;
    nameCategories();
    notice(tx("js-title-failed"));
  }
  target.disabled = false;
});

/* ---- chapter menu ---- */
const chapterMenu = document.getElementById("chapter-menu");
const FLAGS = { bookmark: ["data-marked", true], unbookmark: ["data-marked", false], delete: ["data-saved", false] };
/** What a screen reader hears once it is done. */
const DONE = {
  read: (name) => tx("js-title-done-read", { name }), unread: (name) => tx("js-title-done-unread", { name }),
  bookmark: (name) => tx("js-title-done-bookmark", { name }), unbookmark: (name) => tx("js-title-done-unbookmark", { name }),
  delete: (name) => tx("js-title-done-delete", { name }), download: (name) => tx("js-title-done-download", { name }),
};
let chapterRow = null;
document.addEventListener("click", (e) => {
  const opener = e.target.closest("[data-menu]");
  if (!opener) return;
  chapterRow = opener.closest(".chapter");
  for (const flag of ["data-marked", "data-saved", "data-device"]) chapterMenu.toggleAttribute(flag, chapterRow.hasAttribute(flag));
  document.getElementById("chapter-menu-title").textContent = chapterRow.dataset.name;
  document.getElementById("chapter-source").href = at(`/r/${chapterRow.dataset.id}/source`);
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
      const rows = readingOrder(row);
      const from = rows.indexOf(row);
      await keepChapters(rows.slice(from, from + 5).map((r) => r.dataset.id));
    } else if (act === "read-before") {
      const rows = readingOrder(row);
      const earlier = rows.slice(0, rows.indexOf(row)).filter((r) => !("read" in r.dataset));
      if (!earlier.length) return;
      await change(earlier.map((r) => +r.dataset.id), "read");
      for (const r of earlier) r.setAttribute("data-read", "");
      tell(tx("js-title-marked-read", { n: earlier.length }));
    } else {
      await change([+row.dataset.id], act);
      if (FLAGS[act]) row.toggleAttribute(...FLAGS[act]);
      if (DONE[act]) tell(DONE[act](row.dataset.name));
    }
  } catch {
    notice(tx("js-title-failed"));
  }
});

/* ---- About, Comments and Other: one tab at a time, the last one remembered on this device ---- */
const tabs = [...document.querySelectorAll("[role=tab][data-tab]")];
const TAB_KEY = "title-tab";
function openTab(tab, focus = false) {
  for (const other of tabs) {
    const isOn = other === tab;
    other.setAttribute("aria-selected", String(isOn));
    other.tabIndex = isOn ? 0 : -1;
    document.getElementById(other.getAttribute("aria-controls")).hidden = !isOn;
  }
  if (focus) tab.focus();
  localStorage.setItem(TAB_KEY, tab.dataset.tab);
  dispatchEvent(new CustomEvent("tab", { detail: tab.dataset.tab }));
}
for (const tab of tabs) tab.addEventListener("click", () => openTab(tab));
document.querySelector("[role=tablist]")?.addEventListener("keydown", (e) => {
  const at = tabs.indexOf(document.activeElement);
  if (at < 0) return;
  const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: tabs.length - 1 }[e.key];
  if (to === undefined) return;
  e.preventDefault();
  openTab(tabs[(to + tabs.length) % tabs.length], true);
});
{
  const remembered = tabs.find((tab) => tab.dataset.tab === localStorage.getItem(TAB_KEY));
  if (remembered && remembered !== tabs[0]) openTab(remembered);
}

/* ---- tags and the description: two lines at first, the rest on request ---- */
const offerMore = () => {
  for (const button of document.querySelectorAll("[data-unfold]")) {
    const block = document.getElementById(button.dataset.unfold);
    const isOpen = button.getAttribute("aria-expanded") === "true";
    // Only when something is cut off; an open one keeps its button to fold again.
    button.hidden = !isOpen && block.scrollHeight <= block.clientHeight + 1;
  }
};
// On the document, as the part from AniList can be replaced.
document.addEventListener("click", (e) => {
  const button = e.target.closest("[data-unfold]");
  if (!button) return;
  const isOpen = button.getAttribute("aria-expanded") !== "true";
  document.getElementById(button.dataset.unfold).classList.toggle("folded", !isOpen);
  button.setAttribute("aria-expanded", String(isOpen));
  (button.querySelector(".fold-label") ?? button).textContent = isOpen ? button.dataset.less : button.dataset.more;
});
offerMore();
addEventListener("resize", offerMore);
addEventListener("tab", offerMore);
document.fonts?.ready.then(offerMore);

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
    document.getElementById("chapters-more").close();
    if (!row) return notice(tx("js-title-no-such-chapter"));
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

/* ---- choosing several chapters and changing them at once ---- */
const bar = document.getElementById("selection");
if (bar && chapterList) {
  const rows = () => [...chapterList.querySelectorAll(".chapter")];
  const chosen = () => rows().filter((row) => row.classList.contains("selected"));
  const isInSight = (row) => row.offsetParent !== null; // no filter, note or spare copy hides it
  let selecting = false, last = null;
  const mark = (row, on) => {
    row.classList.toggle("selected", on);
    row.querySelector("a").setAttribute("aria-pressed", on);
  };
  const show = () => {
    const n = chosen().length;
    document.getElementById("selection-count").textContent = tx("js-title-chapter-count", { n });
    for (const button of bar.querySelectorAll("[data-needs]")) button.disabled = n === 0;
  };
  function start() {
    if (selecting) return;
    selecting = true;
    document.body.classList.add("selecting");
    bar.hidden = false;
    history.pushState({ selecting: true }, "");
    for (const row of rows()) {
      row.querySelector("a").setAttribute("role", "button");
      row.querySelector("a").setAttribute("aria-pressed", "false");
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
    if (hadFocus) document.getElementById("chapters-select").focus();
    for (const row of rows()) {
      row.classList.remove("selected");
      row.querySelector("a").removeAttribute("role");
      row.querySelector("a").removeAttribute("aria-pressed");
    }
    if (!fromHistory && history.state?.selecting) history.back();
  }
  addEventListener("popstate", () => stop(true));
  addEventListener("keydown", (e) => { if (e.key === "Escape" && selecting && !document.querySelector("dialog[open]")) stop(false); });
  document.getElementById("chapters-select").addEventListener("click", () => (selecting ? stop(false) : start()));
  chapterList.addEventListener("click", (e) => {
    const row = e.target.closest(".chapter");
    if (!selecting || !row || e.target.closest("button")) return;
    e.preventDefault();
    if (e.shiftKey && last) {
      const shown = rows().filter(isInSight);
      const [from, to] = [shown.indexOf(last), shown.indexOf(row)].sort((a, b) => a - b);
      for (const r of shown.slice(from, to + 1)) mark(r, true);
    } else {
      mark(row, !row.classList.contains("selected"));
    }
    last = row;
    show();
  });

  // What each change does to the rows, so the list stays right without loading again.
  const FLAG = { read: ["data-read", true], unread: ["data-read", false], bookmark: ["data-marked", true], unbookmark: ["data-marked", false], delete: ["data-saved", false] };
  bar.addEventListener("click", async (e) => {
    const what = e.target.closest("button[data-select]")?.dataset.select;
    if (!what) return;
    e.target.closest("dialog")?.close(); // the menu with the rest
    if (what === "done") return stop(false);
    if (what === "all") {
      for (const row of rows().filter(isInSight)) mark(row, true);
      return show();
    }
    const list = chosen();
    const n = list.length;
    if (what === "delete" && !(await sure(tx("js-title-delete-question", { n }), tx("js-title-delete")))) return;
    if (what === "download" && n > 10 && !(await sure(tx("js-title-download-question", { n }), tx("js-title-download")))) return;
    for (const button of bar.querySelectorAll("button")) button.disabled = true;
    try {
      if (what === "keep") {
        await keepChapters(list.map((row) => row.dataset.id));
      } else {
        await change(list.map((row) => +row.dataset.id), what);
        if (FLAG[what]) for (const row of list) row.toggleAttribute(...FLAG[what]);
      }
      if (what === "download") location.href = at("/downloads");
      else {
        stop(false);
        if (DONE[what]) tell(DONE[what](tx("js-title-chapter-count", { n })));
      }
    } catch {
      notice(tx("js-title-failed"));
    }
    for (const button of bar.querySelectorAll("button")) button.disabled = false;
    show();
  });
}

/* ---- a note of one's own, sharing, and the larger cover ---- */
document.getElementById("note-form")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  const form = e.currentTarget, note = form.note.value.trim();
  const button = form.querySelector("button:not([type])");
  button.disabled = true;
  try {
    await send(at("/api/note"), { id: +form.dataset.manga, note });
    const text = document.getElementById("note-text");
    text.textContent = note;
    text.hidden = !note;
    text.previousElementSibling.querySelector("h2").hidden = !note;
    document.getElementById("note-button").textContent = note ? tx("js-title-edit-note") : tx("js-title-add-note");
    form.closest("dialog").close();
    tell(note ? tx("js-title-note-saved") : tx("js-title-note-removed"));
  } catch {
    notice(tx("js-title-failed"));
  }
  button.disabled = false;
});
actions.share = async (button) => {
  const url = new URL(location.pathname, location.origin).href;
  if (navigator.share) {
    try { await navigator.share({ title: button.dataset.share, url }); } catch { /* closed without sharing */ }
    return;
  }
  try {
    await navigator.clipboard.writeText(url);
    tell(tx("js-title-link-copied"));
  } catch {
    typed(tx("js-title-copy-link"), url, tx("js-title-done"));
  }
};
/* ---- a new cover: Mangarove keeps covers for good, so a changed one comes only when asked for ---- */
actions.newCover = async (button) => {
  const url = at(`/cover/${button.dataset.newCover}`);
  await send(at("/api/covers"), { id: +button.dataset.newCover });
  // This browser keeps the old one too: in its cache, and with chapters kept on this device.
  await fetch(url, { cache: "reload" }).catch(() => {});
  const fresh = await fetch(`${url}?fresh=${Date.now()}`, { cache: "no-store" }).catch(() => null);
  if (fresh?.ok && "caches" in window) {
    for (const name of await caches.keys()) {
      const cache = await caches.open(name);
      if (await cache.match(url)) await cache.put(url, fresh.clone());
    }
  }
  for (const img of document.querySelectorAll(`img[src="${url}"], img[src^="${url}?"]`)) img.src = `${url}?v=${Date.now()}`;
  tell(tx("js-title-new-cover"));
};
document.querySelector("[data-open=cover-view]")?.addEventListener("click", () => {
  const full = document.getElementById("cover-full");
  if (!full.src) full.src = full.dataset.src; // only fetched when asked for
});

/* ---- groups of this title: order them, hide some ---- */
const groupOrder = document.getElementById("group-order");
if (groupOrder) {
  groupOrder.addEventListener("click", (e) => {
    const button = e.target.closest("[data-step]");
    if (!button) return;
    const item = button.closest("li");
    const other = +button.dataset.step < 0 ? item.previousElementSibling : item.nextElementSibling;
    if (!other) return;
    if (+button.dataset.step < 0) other.before(item); else other.after(item);
    button.focus();
  });
  const saveGroups = async (order, hidden) => {
    try {
      await send(at("/api/groups"), { id: +groupOrder.dataset.manga, order, hidden });
      location.reload();
    } catch {
      notice(tx("js-title-failed"));
    }
  };
  document.getElementById("groups-save").addEventListener("click", () => {
    const items = [...groupOrder.children];
    saveGroups(items.map((item) => item.dataset.group), items.filter((item) => !item.querySelector("input").checked).map((item) => item.dataset.group));
  });
  document.getElementById("groups-reset").addEventListener("click", () => saveGroups([], []));
}

/* ---- discussion from AniList ---- */
const fromAniList = document.getElementById("from-anilist");
/** After the link to AniList changed, the About tab shows the names and details of the new one. */
async function refreshAbout(linked) {
  if (!fromAniList || !linked || fromAniList.dataset.linked === linked) return;
  fromAniList.dataset.linked = linked;
  try {
    const reply = await fetch(fromAniList.dataset.src);
    if (reply.ok) fromAniList.innerHTML = await reply.text();
    offerMore();
  } catch { /* shown on the next visit */ }
}
const discussion = document.getElementById("discussion");
if (discussion) {
  // A look up saves a match and sends the name to AniList, so it is a POST that only this site can make.
  const load = async (look = null) => {
    try {
      const reply = await (look ? post(discussion.dataset.src, look) : fetch(discussion.dataset.src));
      if (!reply.ok) throw new Error(reply.status);
      discussion.innerHTML = await reply.text();
      refreshAbout(discussion.querySelector("[data-linked]")?.dataset.linked ?? "");
    } catch {
      discussion.querySelector("p")?.replaceChildren(tx("js-title-discussion-failed"));
    }
  };
  discussion.addEventListener("click", async (e) => {
    const button = e.target.closest("button");
    if (!button) return;
    if ("anilistFind" in button.dataset) return load({});
    if ("anilistChoose" in button.dataset) return load({ choose: "1" });
    if ("anilistRetry" in button.dataset) return load();
    if ("anilist" in button.dataset) {
      button.disabled = true;
      try {
        await send(at("/api/anilist"), { manga: +discussion.dataset.manga, anilist: +button.dataset.anilist });
        load();
      } catch {
        button.disabled = false;
        notice(tx("js-title-failed"));
      }
    }
  });
  discussion.addEventListener("submit", (e) => {
    e.preventDefault();
    load({ q: new FormData(e.target).get("q") });
  });
  // Only once its tab is open: nothing is asked of AniList for a title nobody looks at.
  let isLoaded = false;
  const loadOnce = () => {
    if (isLoaded || discussion.closest("[hidden]")) return;
    isLoaded = true;
    load();
  };
  addEventListener("tab", loadOnce);
  loadOnce();
}

/* ---- MangaUpdates: the newest chapter out anywhere, and who translates it ---- */
const updates = document.getElementById("from-mangaupdates");
if (updates) {
  // A look up saves a match and sends the name to MangaUpdates, so it is a POST that only this site can make.
  const load = async (look = null) => {
    try {
      const reply = await (look ? post(updates.dataset.src, look) : fetch(updates.dataset.src));
      if (!reply.ok) throw new Error(reply.status);
      updates.innerHTML = await reply.text();
    } catch {
      updates.querySelector("p")?.replaceChildren(tx("js-title-mu-failed"));
    }
  };
  updates.addEventListener("click", async (e) => {
    const button = e.target.closest("button");
    if (!button) return;
    if ("muFind" in button.dataset) return load({});
    if ("muChoose" in button.dataset) return load({ choose: "1" });
    if ("muRetry" in button.dataset) return load();
    if ("mu" in button.dataset) {
      button.disabled = true;
      try {
        await send(at("/api/mangaupdates"), { manga: +updates.dataset.manga, series: +button.dataset.mu });
        load();
      } catch {
        button.disabled = false;
        notice(tx("js-title-failed"));
      }
    }
  });
  updates.addEventListener("submit", (e) => {
    e.preventDefault();
    load({ q: new FormData(e.target).get("q") });
  });
  // Only while its tab is open.
  let isLoaded = false;
  const loadOnce = () => {
    if (isLoaded || updates.closest("[hidden]")) return;
    isLoaded = true;
    load();
  };
  addEventListener("tab", loadOnce);
  loadOnce();
}

/* ---- Trackers: this title's links, found and changed here; Suwayomi sends the progress ---- */
const tracking = document.getElementById("tracking");
if (tracking) {
  // Every change answers with the section as it is after.
  const load = async (change = null) => {
    tracking.setAttribute("aria-busy", "true");
    try {
      const reply = await (change ? post(tracking.dataset.src, change) : fetch(tracking.dataset.src));
      if (!reply.ok) throw new Error(reply.status);
      tracking.innerHTML = await reply.text();
      if (change && change.op !== "search") markChanged();
    } catch {
      notice(tx("js-title-failed"));
    } finally {
      tracking.removeAttribute("aria-busy");
    }
  };
  tracking.addEventListener("click", async (e) => {
    const button = e.target.closest("button[data-track-op]");
    if (!button) return;
    const record = +button.closest("[data-record]")?.dataset.record;
    const name = button.closest("[data-record]")?.dataset.trackerName;
    const op = button.dataset.trackOp;
    let change = { op };
    if (op === "search") change = { op, tracker: +button.dataset.tracker, q: button.dataset.q };
    if (op === "bind") change = { op, tracker: +button.dataset.tracker, remote: button.dataset.remote, private: !!tracking.querySelector("[data-track-private]")?.checked };
    if (op === "refresh") change = { op, record };
    if (op === "take") {
      if (!await sure(button.dataset.what, tx("js-title-mark-them-read"))) return;
      change = { op, upto: +button.dataset.upto };
    }
    if (op === "unbind") {
      const question = tx("js-title-unlink-question", { name });
      if (!await sure(question, tx("js-title-unlink"))) return;
      const remove = "canRemove" in button.dataset && await askSite(tx("js-title-remove-there-question", { name }), { yes: tx("js-title-remove-there"), no: tx("js-title-keep-there"), safe: true });
      change = { op, record, remove };
    }
    button.disabled = true;
    await load(change);
  });
  tracking.addEventListener("submit", (e) => {
    e.preventDefault();
    const form = new FormData(e.target);
    if ("trackSearch" in e.target.dataset) return load({ op: "search", tracker: +e.target.dataset.trackSearch, q: form.get("q") });
    const change = { op: "update", record: +e.target.dataset.trackUpdate, status: +form.get("status"), chapter: +form.get("chapter") };
    if (form.has("score")) change.score = form.get("score");
    if (form.has("start")) { change.start = form.get("start"); change.finish = form.get("finish"); }
    if (e.target.querySelector("[name=private]")) change.private = form.has("private");
    load(change);
  });
  // Only while its tab is open.
  let isLoaded = false;
  const loadOnce = () => {
    if (isLoaded || tracking.closest("[hidden]")) return;
    isLoaded = true;
    load();
  };
  addEventListener("tab", loadOnce);
  loadOnce();
}
