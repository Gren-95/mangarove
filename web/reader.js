"use strict";
// The browser scrolls and draws the pages itself. This script only decides what to load,
// keeps track of the page being read, and adds the next chapter before it is needed.
const $ = (id) => document.getElementById(id);
const strip = $("strip");
const bar = $("progress").firstElementChild;
const root = document.documentElement;
// Screens left in the chapter when the next one is added.
const LOAD_AHEAD = { early: 4, late: 1 };
const SAVE_DELAY = 700;

const send = (url, body, keepalive = false) =>
  fetch(url, { method: "POST", keepalive, headers: { "content-type": "application/json", "x-yomu": "1" }, body: JSON.stringify(body) })
    .then((reply) => { if (!reply.ok) throw new Error(reply.status); });

/* ---- settings: the server puts them on the root element ---- */
const setting = (name) => root.dataset[name];
addEventListener("setting", ({ detail }) => {
  if (detail !== "quality") return locate();
  // Pages that are already loaded have the old quality, so start again from this page.
  flush(true);
  const save = part && !("read" in part.dataset) ? saveProgress({ id: +part.dataset.id, page, read: false }, true) : Promise.resolve();
  save.catch(() => {}).finally(() => location.reload());
});

/* ---- loading pages: one after another, so the page being read always comes first ---- */
let loading = false;
function pump() {
  if (loading) return;
  const page = strip.querySelector("img[data-src].urgent") || strip.querySelector("img[data-src]");
  if (!page) return;
  loading = true;
  const done = (ok) => {
    loading = false;
    page.classList.remove("unsized", "urgent");
    page.classList.toggle("failed", !ok);
    pump();
  };
  page.onload = () => done(true);
  page.onerror = () => { page.dataset.retry = page.src; done(false); };
  page.src = setting("quality") === "original" ? page.dataset.src : `${page.dataset.src}&q=${setting("quality")}`;
  page.removeAttribute("data-src");
}
const near = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) target.classList.toggle("urgent", isIntersecting && "src" in target.dataset);
  pump();
}, { rootMargin: "100% 0px" });

/* ---- chapters ---- */
let busy = false;
const parts = () => strip.children;
function adopt(part) {
  for (const page of part.querySelectorAll("img")) near.observe(page);
  pump();
}
async function addNext() {
  const last = parts()[parts().length - 1];
  if (busy) return;
  if (!last.dataset.next) { $("end").hidden = false; return; }
  busy = true;
  $("stuck").hidden = true;
  try {
    const reply = await fetch(`/part/${last.dataset.next}`);
    if (!reply.ok) throw new Error(reply.status);
    const holder = document.createElement("template");
    holder.innerHTML = await reply.text();
    const part = holder.content.firstElementChild;
    strip.append(part);
    adopt(part);
    showDevice();
    busy = false;
  } catch {
    $("stuck").hidden = false; // busy stays set until "Try again"
  }
}
$("again").onclick = () => { busy = false; addNext(); };

/* ---- where am I ---- */
let part = null, page = -1, timer = 0, pending = null;
function flush(keepalive = false) {
  clearTimeout(timer);
  if (!pending) return;
  const body = pending;
  pending = null;
  markChanged();
  saveProgress(body, keepalive);
}
function note(chapter, index, read) {
  if ("read" in chapter.dataset) return; // never move a finished chapter back
  if (pending && pending.id !== +chapter.dataset.id) flush();
  if (read) {
    chapter.dataset.read = "";
    $("toc").querySelector(`[href="/r/${chapter.dataset.id}"]`)?.setAttribute("data-read", "");
  }
  pending = { id: +chapter.dataset.id, page: index, read };
  clearTimeout(timer);
  if (read) flush(); else timer = setTimeout(flush, SAVE_DELAY);
}
function locate() {
  const middle = innerHeight / 2;
  let current = parts()[0];
  for (const candidate of parts()) if (candidate.getBoundingClientRect().top <= middle) current = candidate;
  const pages = current.querySelectorAll("img");
  let low = 0, high = pages.length - 1;
  while (low < high) {
    const mid = (low + high + 1) >> 1;
    if (pages[mid].getBoundingClientRect().top <= middle) low = mid; else high = mid - 1;
  }
  // Every chapter that has been scrolled past is finished.
  for (const candidate of parts()) {
    const images = candidate.querySelectorAll("img");
    const loaded = !images[images.length - 1].classList.contains("unsized");
    if (loaded && candidate.getBoundingClientRect().bottom <= innerHeight + 2) note(candidate, images.length - 1, true);
  }
  if (current !== part) {
    part = current;
    page = -1;
    const { id, name, prev, next } = part.dataset;
    $("where").textContent = name;
    document.title = name;
    history.replaceState(null, "", `/r/${id}`);
    for (const [link, target] of [["prev", prev], ["next", next]]) {
      if (target) $(link).href = `/r/${target}`; else $(link).removeAttribute("href");
    }
    showKept();
    $("mark").toggleAttribute("data-marked", "marked" in part.dataset);
    const toc = $("toc");
    toc.querySelector("[aria-current]")?.removeAttribute("aria-current");
    const entry = toc.querySelector(`[href="/r/${id}"]`);
    if (entry) {
      entry.setAttribute("aria-current", "page");
      toc.scrollTop = entry.offsetTop - toc.offsetTop - toc.clientHeight / 3;
    }
  }
  if (setting("progress") === "on") {
    const box = current.getBoundingClientRect();
    const done = Math.min(1, Math.max(0, (innerHeight - box.top) / box.height));
    bar.style.transform = `scaleX(${done})`;
  }
  if (low !== page) {
    page = low;
    $("count").textContent = `${page + 1} / ${pages.length}`;
    if (moved) note(part, page, false);
  }
  if (root.scrollHeight - scrollY - innerHeight < innerHeight * LOAD_AHEAD[setting("ahead")]) addNext();
}

let queued = false, moved = false, lastY = 0;
addEventListener("scroll", () => {
  if (queued) return;
  queued = true;
  requestAnimationFrame(() => {
    queued = false;
    if (Math.abs(scrollY - lastY) > 12) {
      const down = scrollY > lastY;
      if (moved && setting("bars") === "hide") root.classList.toggle("immersed", down);
      lastY = scrollY;
    }
    locate();
  });
}, { passive: true });
for (const type of ["wheel", "touchmove", "keydown", "pointerdown"]) addEventListener(type, () => { moved = true; }, { passive: true });

strip.addEventListener("click", (e) => {
  const image = e.target;
  if (image.classList.contains("failed")) {
    image.dataset.src = image.dataset.retry.replace(/&q=\w+$/, "");
    image.classList.replace("failed", "unsized");
    image.classList.add("urgent");
    image.removeAttribute("src");
    return pump();
  }
  root.classList.toggle("immersed");
});
$("mark").onclick = async () => {
  const target = part, isOn = !("marked" in target.dataset);
  try {
    await send("/api/chapters", { ids: [+target.dataset.id], action: isOn ? "bookmark" : "unbookmark" });
    target.toggleAttribute("data-marked", isOn);
    if (target === part) $("mark").toggleAttribute("data-marked", isOn);
  } catch { alert("That did not work. Please try again."); }
};
const showKept = () => { if (part) $("keep").toggleAttribute("data-device", "device" in part.dataset); };
addEventListener("device", showKept);
$("keep").onclick = async () => {
  const id = part.dataset.id;
  $("keep").disabled = true;
  if ("device" in part.dataset) await dropChapters([id]); else await keepChapters([id]);
  $("keep").disabled = false;
};
addEventListener("keydown", (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector("dialog[open]")) return;
  if (e.key === "n" || e.key === "ArrowRight") $("next").click();
  if (e.key === "p" || e.key === "ArrowLeft") $("prev").click();
  if (e.key === "Escape") document.querySelector("#top a").click();
});
// Replace instead of adding history entries, so one step back always leaves the reader.
for (const holder of ["bottom", "toc"]) $(holder).addEventListener("click", (e) => {
  const link = e.target.closest("a[href]");
  if (!link || e.ctrlKey || e.metaKey || e.shiftKey) return;
  e.preventDefault();
  flush(true);
  location.replace(link.href);
});
addEventListener("pagehide", () => flush(true));
document.addEventListener("visibilitychange", () => { if (document.hidden) flush(true); });

/* ---- start ---- */
history.scrollRestoration = "manual";
const first = parts()[0];
// Progress made without a connection is newer than what the server put in the page.
const offlineProgress = unsent.read()[first.dataset.id];
const start = offlineProgress && !offlineProgress.read ? offlineProgress.page : +first.dataset.start;
const images = first.querySelectorAll("img");
for (const image of [...images].slice(start, start + 2)) image.classList.add("urgent");
if (start > 0) {
  const target = images[start];
  const jump = () => { if (!moved) target.scrollIntoView(); };
  jump();
  target.addEventListener("load", jump, { once: true });
}
adopt(first);
locate();
