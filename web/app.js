"use strict";
// What every page but the reader shares. Each page adds its own script for the rest.
// A refusal by Suwayomi or a source comes with its reason in words (src/app.rs, outcome).
const send = async (url, body, keepalive = false) => {
  const reply = await post(url, body, keepalive);
  if (!reply.ok) throw Object.assign(new Error(reply.status), { said: reply.headers.has("x-mangarove-error") ? await reply.text() : "" });
  markChanged();
};
const change = (ids, action) => send(at("/api/chapters"), { ids, action }).then(() => { if (action === "download") window.watchWork?.(true); });

const category = (body) => send(at("/api/category"), body, true);

/** The numbers beside the library and its categories, after a change on this page. */
async function recount() {
  try {
    const counts = await (await fetch(at("/api/counts"), { headers: { "x-mangarove": "1" } })).json();
    for (const place of document.querySelectorAll("[data-count]")) place.textContent = counts[place.dataset.count] ?? 0;
  } catch { /* the next page has them */ }
}

/* ---- buttons: data-<action> runs what a page script put in `actions` ---- */
// An action returns "keep" to leave the button disabled, for example while it is queued.
const actions = {
  reload: () => location.reload(),
  // From the title's source, on the server: the page loads again once it is done.
  refreshWork: async (button, row) => {
    await startWork({ action: "refresh", ids: [+row.dataset.id] });
    return "keep";
  },
  mangaDo: async (button, row) => {
    if (button.dataset.confirm && !(await sure(button.dataset.confirm, button.dataset.yes))) return;
    await send(at("/api/manga"), { id: +row.dataset.id, action: button.dataset.mangaDo });
    button.dataset.after ? location.assign(button.dataset.after) : location.reload();
    return "keep";
  },
};
document.addEventListener("click", async (e) => {
  const button = e.target.closest("button");
  if (!button || button.closest("dialog:not([data-under]), #automation, #device")) return;
  const name = Object.keys(actions).find((key) => key in button.dataset);
  if (!name) return;
  // Disabled while it works, which drops the focus: it comes back after, for keyboard use.
  const hadFocus = document.activeElement === button;
  button.disabled = true;
  try {
    if ((await actions[name](button, button.closest("[data-id]"))) === "keep") return;
  } catch (error) {
    await notice(error.said || tx("js-common-failed"));
  }
  button.disabled = false;
  if (hadFocus && focusLost()) button.focus();
});

/* ---- menus that open an address ---- */
for (const menu of document.querySelectorAll("[data-go]")) menu.addEventListener("change", () => location.replace(menu.value));
addEventListener("pageshow", () => {
  // A page restored from memory still shows the choice that led away from it.
  for (const menu of document.querySelectorAll("[data-go]")) {
    menu.selectedIndex = Math.max(0, [...menu.options].findIndex((option) => option.defaultSelected));
  }
});

/* ---- always, never or as usual: what Suwayomi does with a category ---- */
document.addEventListener("change", async ({ target }) => {
  if (!target.matches("select[data-include]")) return;
  target.disabled = true;
  try {
    await send(at("/api/categories/include"), { id: +target.dataset.category, what: target.dataset.include, value: target.value });
  } catch {
    notice(tx("js-common-failed"));
  }
  target.disabled = false;
});

/* ---- recent searches, kept on this device, under fields marked data-recent ---- */
const RECENT_KEPT = 8;
for (const field of document.querySelectorAll("input[data-recent]")) {
  const key = `recent-${field.dataset.recent}`;
  const read = () => {
    try { const list = JSON.parse(localStorage.getItem(key) ?? "[]"); return Array.isArray(list) ? list.filter((t) => typeof t === "string") : []; } catch { return []; }
  };
  const write = (list) => { try { localStorage.setItem(key, JSON.stringify(list)); } catch { /* full: not worth a word */ } };
  const remember = () => {
    const text = field.value.trim();
    if (text) write([text, ...read().filter((t) => t.toLowerCase() !== text.toLowerCase())].slice(0, RECENT_KEPT));
  };
  const box = document.createElement("div");
  box.className = "recent absolute inset-x-0 top-full z-20 mt-1 rounded-md border border-line bg-raised py-1 shadow-lg";
  box.hidden = true;
  field.parentElement.classList.add("relative");
  field.parentElement.append(box);
  const show = () => {
    const list = read();
    box.hidden = !list.length || field.value.trim() !== "";
    if (box.hidden) return;
    box.replaceChildren();
    const head = document.createElement("div");
    head.className = "flex items-center justify-between pl-3 text-xs text-muted";
    head.innerHTML = '<span></span><button type="button" class="min-h-9 px-3 hover:text-fg" data-recent-clear></button>';
    head.firstChild.textContent = tx("js-common-recent");
    head.lastChild.textContent = tx("js-common-recent-clear");
    box.append(head);
    for (const text of list) {
      const row = document.createElement("div");
      row.className = "flex items-center";
      const use = Object.assign(document.createElement("button"), { type: "button", className: "min-h-10 min-w-0 flex-1 truncate px-3 text-left text-sm hover:text-highlight", textContent: text });
      use.dataset.recentUse = text;
      const drop = Object.assign(document.createElement("button"), { type: "button", className: "min-h-10 px-3 text-muted hover:text-fg" });
      // The cross of the site's icons (x-lg), drawn here as the list is made by script.
      drop.innerHTML = '<svg xmlns="http://www.w3.org/2000/svg" aria-hidden="true" width="16" height="16" fill="currentColor" viewBox="0 0 16 16"><path d="M2.146 2.854a.5.5 0 1 1 .708-.708L8 7.293l5.146-5.147a.5.5 0 0 1 .708.708L8.707 8l5.147 5.146a.5.5 0 0 1-.708.708L8 8.707l-5.146 5.147a.5.5 0 0 1-.708-.708L7.293 8z"/></svg>';
      drop.dataset.recentDrop = text;
      drop.setAttribute("aria-label", tx("js-common-recent-remove", { search: text }));
      row.append(use, drop);
      box.append(row);
    }
  };
  field.addEventListener("focus", show);
  field.addEventListener("input", show);
  // Tab goes on into the list; it closes once the focus leaves both.
  const leave = (e) => { if (e.relatedTarget !== field && !box.contains(e.relatedTarget)) box.hidden = true; };
  field.addEventListener("blur", leave);
  box.addEventListener("focusout", leave);
  const escape = (e) => { if (e.key === "Escape" && !box.hidden) { box.hidden = true; field.focus(); } };
  field.addEventListener("keydown", escape);
  box.addEventListener("keydown", escape);
  box.addEventListener("mousedown", (e) => e.preventDefault()); // keeps the field focused
  box.addEventListener("click", (e) => {
    const button = e.target.closest("button");
    if (!button) return;
    if ("recentClear" in button.dataset) {
      write([]);
      box.hidden = true;
      field.focus();
    } else if ("recentDrop" in button.dataset) {
      write(read().filter((t) => t !== button.dataset.recentDrop));
      // The button is gone with the list redrawn: the focus goes back to the field.
      if (document.activeElement === button) field.focus();
      show();
    } else {
      field.value = button.dataset.recentUse;
      box.hidden = true;
      if (field.form) field.form.requestSubmit(); else field.dispatchEvent(new Event("input", { bubbles: true }));
      remember();
    }
  });
  if (field.form) field.form.addEventListener("submit", remember); else field.addEventListener("change", remember);
}

/* ---- the filters and the order (src/filter_ui.rs): a choice loads the page again, with the panel as it was ---- */
{
  // Not those above: "Clear filters" comes and goes, which would shift the count.
  const links = (panel) => [...panel.querySelectorAll(".sheet-body :is(a, select)")];
  const comeBack = (href, choice, panel) => sessionStorage.setItem("panel",
    JSON.stringify([href, panel.id, scrollY, panel.querySelector(".sheet-body").scrollTop, links(panel).indexOf(choice)]));
  document.addEventListener("click", (e) => {
    const link = e.target.closest("[data-under] a[data-replace]"), panel = link?.closest("dialog");
    if (!panel || !e.defaultPrevented) return;
    comeBack(link.href, link, panel);
  });
  document.addEventListener("change", ({ target }) => {
    if (target.matches("[data-under] select[data-go]")) comeBack(new URL(target.value, location).href, target, target.closest("dialog"));
  });
  const [href, id, page, inside, index] = JSON.parse(sessionStorage.getItem("panel") ?? "[]");
  sessionStorage.removeItem("panel");
  // Only on the page the choice led to.
  const panel = href === location.href && document.querySelector(`#${id}[data-under]`);
  if (panel) {
    scrollTo(0, page);
    document.querySelector(`[data-open=${id}]`).focus({ preventScroll: true });
    panel.style.animation = "none";
    panel.showModal();
    panel.querySelector(".sheet-body").scrollTop = inside;
    links(panel)[index]?.focus({ preventScroll: true });
  }
}

/* ---- on phones: a group of controls that opens from one button ---- */
document.addEventListener("click", (e) => {
  const button = e.target.closest("[data-phone-fold]");
  if (!button) return;
  const isOpen = document.getElementById(button.dataset.phoneFold).classList.toggle("tools-open");
  button.setAttribute("aria-expanded", String(isOpen));
  if (!button.dataset.keep) return;
  const open = new Set(document.cookie.match(/mangarove_folds=([^;]+)/)?.[1].split("."));
  open[isOpen ? "add" : "delete"](button.dataset.keep);
  keep("folds", [...open].join("."));
});

/* ---- back to the top of a long page (the setting "totop") ---- */
{
  const button = document.getElementById("to-top");
  if (button) {
    let frame = 0;
    const update = () => {
      frame = 0;
      button.hidden = document.documentElement.dataset.totop === "off" || scrollY < innerHeight * 2;
    };
    addEventListener("scroll", () => { frame ||= requestAnimationFrame(update); }, { passive: true });
    button.addEventListener("click", () => {
      scrollTo({ top: 0, behavior: "smooth" });
      // The keyboard goes back up too: to the page's first heading, or its main part.
      const target = document.querySelector("main h1") ?? document.querySelector("main");
      target?.setAttribute("tabindex", "-1");
      target?.focus({ preventScroll: true });
    });
    update();
  }
}

/* ---- background work: the line in the menu (src/pages/work.rs) ---- */
// While something runs it is asked for again. A page waiting for work (data-work-wait), or about a
// title that work changes (data-work-title), loads again once that work is done.
{
  const boxes = [...document.querySelectorAll("[data-work]")];
  const waitFor = document.querySelector("[data-work-wait]")?.dataset.workWait;
  const title = document.querySelector("[data-work-title]")?.dataset.workTitle;
  const lines = () => [...(boxes[0]?.querySelectorAll("[data-task]") ?? [])];
  const about = (line) => title && line.dataset.titles.split(",").includes(title);
  const seen = new Set(lines().filter((l) => l.dataset.running && about(l)).map((l) => l.dataset.task));
  // Put away by hand, or by themselves once done; a failure stays until it is put away.
  const DONE_SHOWS = 8000;
  const away = new Set(), leaving = new Set();
  const state = (line) => `${line.dataset.task} ${line.dataset.running ?? ""}`;
  const tidy = () => {
    for (const box of boxes) {
      const all = [...box.querySelectorAll("[data-task]")];
      // Also in an answer that was on its way when it was put away.
      for (const line of all) if (away.has(state(line))) line.hidden = true;
      box.hidden = all.every((line) => line.hidden);
    }
    for (const line of lines()) {
      if (line.hidden || line.dataset.running || "failed" in line.dataset || leaving.has(state(line))) continue;
      leaving.add(state(line));
      setTimeout(putAway, DONE_SHOWS, line);
    }
  };
  const putAway = (line) => {
    away.add(state(line));
    tidy();
    post(at("/api/work/dismiss"), { id: +line.dataset.task }).catch(() => {}); // gone from this page either way
  };
  document.addEventListener("click", (e) => {
    const line = e.target.closest("[data-work-dismiss]")?.closest("[data-task]");
    if (line) putAway(line);
  });
  tidy();
  let watching = false;
  let wasRunning = new Set(lines().filter((l) => l.dataset.running).map((l) => l.dataset.task));
  window.watchWork = async (soon = false) => {
    if (watching || !boxes.length) return;
    watching = true;
    let pause = soon || waitFor ? 400 : 2000;
    for (;;) {
      await new Promise((resolve) => setTimeout(resolve, pause));
      pause = Math.min(pause * 1.5, 2000);
      let html;
      try {
        const reply = await fetch(at("/work"), { headers: { "x-mangarove": "1" } });
        if (!reply.ok) break;
        html = await reply.text();
      } catch { continue; }
      for (const box of boxes) box.innerHTML = html;
      // Forgotten once gone: downloads are always the same line, also for the next ones.
      const states = new Set(lines().map(state));
      for (const known of [away, leaving]) for (const one of known) if (!states.has(one)) known.delete(one);
      tidy();
      const now = lines();
      if (waitFor && !now.some((l) => l.dataset.task === waitFor && l.dataset.running)) return location.reload();
      // Work that ended changed things: pages kept behind this one load again when shown.
      if (now.some((l) => !l.dataset.running && wasRunning.has(l.dataset.task))) markChanged();
      wasRunning = new Set(now.filter((l) => l.dataset.running).map((l) => l.dataset.task));
      for (const line of now) if (line.dataset.running && about(line)) seen.add(line.dataset.task);
      if (now.some((l) => !l.dataset.running && seen.has(l.dataset.task))) return location.reload();
      if (!now.some((l) => l.dataset.running)) break;
    }
    watching = false;
  };
  if (waitFor || document.querySelector("[data-work][data-running]")) watchWork();
}

/** Starts work on the server that goes on after this page is closed. */
const startWork = async (body) => {
  const reply = await post(at("/api/work"), body);
  if (!reply.ok) throw new Error(reply.status);
  watchWork(true);
  return reply.json();
};
