"use strict";
// The browser scrolls and draws the pages itself. This script only decides what to load,
// keeps track of the page being read, and adds the next chapter before it is needed.
const $ = (id) => document.getElementById(id);
const strip = $("strip");
const root = document.documentElement;
// Screens left in the chapter when the next one is added.
const LOAD_AHEAD = { early: 4, late: 1 };
const SAVE_DELAY = 700;
// Pauses before a page that did not load is asked for again by itself; after these, ask the reader.
const RETRY_PAUSES = [2000, 6000];
// The exact place is kept for this many chapters.
const PLACES_KEPT = 200;
const PLACE_DELAY = 400;
// Long strip: chapters kept before the one being read, and how many screens above the view the others
// leave the page (drop) and come back (add). Apart, so one does not undo the other.
const KEEP_BEHIND = 1;
const BEHIND = { add: 2, drop: 5 };
// The page is changed above the view only once scrolling rests, so a fling is never cut short.
const TIDY_DELAY = 250;

const send = (url, body, keepalive = false) =>
  post(url, body, keepalive)
    .then((reply) => { if (!reply.ok) throw new Error(reply.status); });

/* ---- settings: the server puts them on the root element ---- */
const setting = (name) => root.dataset[name];
addEventListener("setting", ({ detail }) => {
  if (["width", "gap", "mode", "direction"].includes(detail)) keepPage();
  if (detail === "width" || detail === "gap") setZoom(1);
  if (detail !== "quality" && detail !== "trim") return locate();
  // Pages that are already loaded have the old quality, so start again from this page.
  remember();
  flush(true);
  const save = part && !("read" in part.dataset) ? saveProgress({ id: +part.dataset.id, page, read: false }, true) : Promise.resolve();
  save.catch(() => {}).finally(() => location.reload());
});

/* ---- loading pages: one after another, so the page being read always comes first ---- */
const withQuality = (src) => `${src}${pageQuery()}`; // web/offline.js
let loading = false, loadingPage = null;
function pump() {
  if (loading) return;
  const page = strip.querySelector("img[data-src].urgent") || strip.querySelector("img[data-src]");
  if (!page) return;
  loading = true;
  loadingPage = page;
  page.classList.add("loading"); // keeps its spinner (web/tailwind.css)
  const src = page.dataset.src;
  const done = () => { loading = false; loadingPage = null; pump(); };
  page.onload = () => {
    const isNew = page.classList.contains("unsized");
    page.classList.remove("unsized", "urgent", "loading");
    if (isNew) makeRoom(page.naturalHeight, page.naturalWidth);
    done();
  };
  page.onerror = () => { page.classList.remove("urgent", "loading"); broken(page, src); done(); };
  page.src = withQuality(src);
  page.removeAttribute("data-src");
}
/* ---- room for pages whose size is not known yet ---- */
// As tall for their width as the title's other pages are on average. With one screen for each, a
// chapter of tall strips was so short until it loaded that one fling ended in the next chapter.
const shapes = { sum: 0, count: 0, used: 0 };
function makeRoom(height, width) {
  if (height > 0 && width > 0) { shapes.sum += height / width; shapes.count++; }
  const shape = shapes.count ? shapes.sum / shapes.count : 0;
  // Only for a real difference, so the page does not change under the reader with every image.
  if (!shape || Math.abs(shape / shapes.used - 1) < 0.15) return;
  shapes.used = shape;
  steadyView();
  const middle = innerHeight / 2, page = held?.isConnected ? held : null, before = page?.getBoundingClientRect();
  strip.style.setProperty("--room", 1 / shape);
  strip.classList.add("roomy");
  // Measured on the page in sight, as a strip that gets shorter can make the browser scroll by itself.
  // Its top stays, or when it got shorter, the same part of it stays in the middle.
  if (page) {
    const after = page.getBoundingClientRect(), share = (middle - before.top) / before.height;
    moveView(after.top - (after.height < before.height ? middle - share * after.height : before.top));
  }
  for (const one of strip.querySelectorAll(".page")) sized.set(one, one.getBoundingClientRect());
}
const near = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) target.classList.toggle("urgent", isIntersecting && "src" in target.dataset);
  pump();
}, { rootMargin: "100% 0px" });

/* ---- the view stays while pages above it change height ---- */
// A page of unknown size is one screen tall until it loads, then may be many. Why not overflow-anchor:
// web/tailwind.css.
const sized = new WeakMap(); // page -> its size when last seen
function moveView(shift) {
  if (Math.abs(shift) < 0.5) return;
  scrollBy(0, shift);
  if (autoRunning) autoY += shift;
}
function steadyView() {
  let shift = 0, isAbove = !!held?.isConnected;
  for (const target of strip.querySelectorAll(".page")) {
    if (target === held) isAbove = false;
    const was = sized.get(target), now = target.getBoundingClientRect();
    sized.set(target, now);
    // Another width: a new layout, not a page that loaded.
    if (isAbove && was && Math.abs(was.width - now.width) < 1) shift += now.height - was.height;
  }
  moveView(shift);
}
const steady = new ResizeObserver(steadyView);
function swapped(from, to) {
  sized.set(to, sized.get(from));
  if (held === from) held = to;
}

/* ---- pages that did not load ---- */
// A box of the same height stands in until the image has loaded, so nothing moves meanwhile.
const failed = new Map(); // box -> { img, src, number, tries, isLoading }
function broken(img, src) {
  const box = $("failed-page").content.firstElementChild.cloneNode(true);
  // A broken image loses its shape, so take it from the size the server gave, if it knew one.
  const [width, height] = [+img.getAttribute("width"), +img.getAttribute("height")];
  if (width && height) box.style.aspectRatio = `${width} / ${height}`;
  else box.style.height = `${Math.max(img.getBoundingClientRect().height, 192)}px`;
  const number = [...img.parentElement.querySelectorAll(".page")].indexOf(img) + 1;
  img.replaceWith(box);
  swapped(img, box);
  failed.set(box, { img, src, number, tries: 0, isLoading: false });
  later(box);
}
function describe(box, text, canRetry) {
  box.querySelector(".failed-text").textContent = text;
  box.querySelector("[data-retry]").hidden = !canRetry;
  box.querySelector(".spinner").hidden = canRetry;
}
const isWaitingForYou = (entry) => entry.tries >= RETRY_PAUSES.length && !entry.isLoading;
function later(box) {
  const entry = failed.get(box);
  if (entry.tries < RETRY_PAUSES.length) {
    describe(box, tx("js-reader-page-retrying", { n: entry.number }), false);
    setTimeout(() => retry(box), RETRY_PAUSES[entry.tries++]);
  } else {
    describe(box, tx("js-reader-page-failed", { n: entry.number }), true);
  }
  offerAll();
}
function retry(box) {
  const entry = failed.get(box);
  if (!entry || entry.isLoading) return;
  entry.isLoading = true;
  describe(box, tx("js-reader-page-loading", { n: entry.number }), false);
  offerAll();
  const { img } = entry;
  img.onload = () => {
    failed.delete(box);
    img.classList.remove("unsized");
    box.replaceWith(img);
    swapped(box, img);
    offerAll();
    locate();
  };
  img.onerror = () => { entry.isLoading = false; later(box); };
  // A new address, so no cache can answer with the failure again.
  img.src = `${withQuality(entry.src)}&retry=${Date.now()}`;
}
/** "Try all again" shows when more than one page waits for a tap. */
function offerAll() {
  const waiting = [...failed.values()].filter(isWaitingForYou).length;
  for (const box of failed.keys()) box.querySelector("[data-retry-all]").hidden = waiting < 2 || !isWaitingForYou(failed.get(box));
}
const retryAll = () => { for (const box of failed.keys()) retry(box); };

/* ---- chapters ---- */
let busy = false, isOfflineEnd = false;
const parts = () => strip.children;
function adopt(part) {
  for (const page of part.querySelectorAll("img")) {
    near.observe(page);
    steady.observe(page);
  }
  steadyView(); // their sizes now
  for (const page of part.querySelectorAll("img[height]")) makeRoom(+page.getAttribute("height"), +page.getAttribute("width"));
  if (!shapes.count) makeRoom(+part.dataset.shape, 1); // what the server knows of other chapters
  pump();
}
async function addNext() {
  const last = parts()[parts().length - 1];
  if (busy) return;
  if (!last.dataset.next) { $("end").hidden = false; return; }
  busy = true;
  $("stuck").hidden = true;
  $("coming").hidden = false;
  try {
    const reply = await fetch(at(`/part/${last.dataset.next}`));
    if (!reply.ok) {
      // The server says why, when it can; otherwise the general sentence stays.
      if (reply.headers.has("x-mangarove-error")) $("stuck-why").innerHTML = await reply.text();
      throw new Error(reply.status);
    }
    const holder = document.createElement("template");
    holder.innerHTML = await reply.text();
    const part = holder.content.firstElementChild;
    strip.append(part);
    adopt(part);
    showDevice();
    busy = false;
  } catch (error) {
    // busy stays set until "Try again" or the connection returns.
    if (error instanceof TypeError && !(last.dataset.next in onDevice.read())) {
      // No connection, and the next chapter was not kept: the way out, not a button that cannot work.
      isOfflineEnd = true;
      $("end-text").textContent = tx("js-reader-not-on-device");
      $("end").hidden = false;
    } else {
      $("stuck").hidden = false;
    }
  } finally {
    $("coming").hidden = true;
  }
}

/* ---- only a few chapters in the page ---- */
// Chapters far behind leave the page, so images do not pile up. Scrolling back brings them again.
const dropped = new Map(); // chapter id -> whether it was read, for chapters taken out in front
let isAddingPrevious = false, previousAgainAt = 0, tidyTimer = 0;
/** Changes the page above the view, and puts the view back where it was before the next frame. */
function keepView(change) {
  const anchor = part || parts()[0];
  const before = anchor.getBoundingClientRect().top;
  change();
  moveView(anchor.getBoundingClientRect().top - before);
}
/** Takes a chapter out of the page, with everything still waiting on its pages. */
function drop(gone) {
  for (const img of gone.querySelectorAll("img")) {
    near.unobserve(img);
    steady.unobserve(img);
    img.onload = img.onerror = null;
    img.removeAttribute("src"); // its picture can be let go at once
  }
  if (loadingPage && gone.contains(loadingPage)) { loading = false; loadingPage = null; }
  for (const [box, entry] of failed) if (gone.contains(box)) { entry.img.onload = entry.img.onerror = null; failed.delete(box); }
  gone.remove();
}
function tidy() {
  clearTimeout(tidyTimer);
  if (!part || !part.isConnected) return;
  const list = [...parts()];
  const at = list.indexOf(part);
  // Behind: the oldest chapters first, while they are far enough above.
  const behind = [];
  for (const candidate of list.slice(0, Math.max(0, at - KEEP_BEHIND))) {
    if (candidate.getBoundingClientRect().bottom > -innerHeight * BEHIND.drop) break;
    behind.push(candidate);
  }
  if (behind.length && !isAddingPrevious) {
    keepView(() => { for (const gone of behind) { dropped.set(gone.dataset.id, "read" in gone.dataset); drop(gone); } });
  }
  // Ahead, after scrolling back: chapters past the next one, well below the view.
  if (!busy) {
    const ahead = [];
    for (const candidate of list.slice(at + 2).reverse()) {
      if (candidate.getBoundingClientRect().top - innerHeight < innerHeight * (LOAD_AHEAD.early + 2)) break;
      ahead.push(candidate);
    }
    if (ahead.length) {
      keepView(() => ahead.forEach(drop));
      $("end").hidden = true; // the chapter now last has a next one
    }
  }
  pump();
  // Back at the oldest chapter in the page: the one before it, if it was taken out.
  const oldest = parts()[0];
  const previous = oldest.dataset.prev;
  if (previous && dropped.has(previous) && !isAddingPrevious && Date.now() >= previousAgainAt
      && oldest.getBoundingClientRect().top > -innerHeight * BEHIND.add) addPrevious(oldest, previous);
}
const tidySoon = () => { clearTimeout(tidyTimer); tidyTimer = setTimeout(tidy, TIDY_DELAY); };
async function addPrevious(oldest, id) {
  isAddingPrevious = true;
  try {
    const reply = await fetch(at(`/part/${id}`));
    if (!reply.ok) throw new Error(reply.status);
    const holder = document.createElement("template");
    holder.innerHTML = await reply.text();
    const earlier = holder.content.firstElementChild;
    // Only where it belongs: the page may have changed while it came.
    if (!earlier?.classList.contains("part") || parts()[0] !== oldest) return;
    if (dropped.get(id)) earlier.dataset.read = ""; // read here, even if the server has not heard yet
    dropped.delete(id);
    keepView(() => strip.prepend(earlier));
    adopt(earlier);
    showDevice();
  } catch {
    previousAgainAt = Date.now() + 5000; // no connection, or not kept on this device: later
  } finally {
    isAddingPrevious = false;
  }
}

function tryNextAgain() {
  isOfflineEnd = false;
  $("end").hidden = true;
  busy = false;
  addNext();
}
$("again").onclick = tryNextAgain;
addEventListener("online", () => {
  if (isOfflineEnd || !$("stuck").hidden) tryNextAgain();
  retryAll();
});

/* ---- where am I ---- */
let part = null, page = -1, timer = 0, pending = null, saving = Promise.resolve();
function flush(keepalive = false) {
  clearTimeout(timer);
  if (!pending) return;
  const body = pending;
  pending = null;
  markChanged();
  saving = saveProgress(body, keepalive).catch(() => {});
}
/** Both chapter lists, with a chapter's line in each. */
const listed = (id) => [$("toc"), $("drawer-toc")].map((list) => [list, list.querySelector(`[href="${at(`/r/${id}`)}"]`)]);
function note(chapter, index, read) {
  if ("read" in chapter.dataset) return; // never move a finished chapter back
  if (pending && pending.id !== +chapter.dataset.id) flush();
  if (read) {
    chapter.dataset.read = "";
    for (const [, entry] of listed(chapter.dataset.id)) entry?.setAttribute("data-read", "");
  }
  pending = { id: +chapter.dataset.id, page: index, read };
  clearTimeout(timer);
  if (read) flush(); else timer = setTimeout(flush, SAVE_DELAY);
}
// Leaving through the back arrow waits a moment for the last progress (web/nav.js).
beforeLeaving = () => { remember(); flush(true); return saving; };

/* ---- the exact place: how far down the page, kept on this device ---- */
// Suwayomi only stores the page. Pages of long strips can be many screens tall, so the share of the
// page that was scrolled past is kept too. As a share it fits any screen, width and quality.
const places = deviceStore("places"); // chapter id -> { page, offset, at }
const ended = new Set(); // chapters whose end was reached here
let placeTimer = 0;
function remember() {
  clearTimeout(placeTimer);
  if (!moved || !part || page < 0) return;
  const id = part.dataset.id;
  const box = part.getBoundingClientRect();
  if (box.bottom <= innerHeight + 2) return; // at the end the place is forgotten, not kept
  const current = part.querySelectorAll(".page")[page].getBoundingClientRect();
  const offset = Math.min(1, Math.max(0, (innerHeight / 2 - current.top) / current.height));
  places.edit((all) => {
    all[id] = { page, offset: Math.round(offset * 1e4) / 1e4, at: Date.now() };
    const ids = Object.keys(all);
    if (ids.length > PLACES_KEPT) ids.sort((a, b) => all[a].at - all[b].at).slice(0, ids.length - PLACES_KEPT).forEach((old) => delete all[old]);
  });
}
const rememberSoon = () => { clearTimeout(placeTimer); placeTimer = setTimeout(remember, PLACE_DELAY); };

function locate() {
  steadyView();
  const middle = innerHeight / 2;
  let current = parts()[0];
  for (const candidate of parts()) if (candidate.getBoundingClientRect().top <= middle) current = candidate;
  const pages = current.querySelectorAll(".page");
  let low = 0, high = pages.length - 1;
  while (low < high) {
    const mid = (low + high + 1) >> 1;
    if (pages[mid].getBoundingClientRect().top <= middle) low = mid; else high = mid - 1;
  }
  // Every chapter that has been scrolled past is finished.
  for (const candidate of parts()) {
    const all = candidate.querySelectorAll(".page");
    const loaded = !all[all.length - 1].classList.contains("unsized");
    if (loaded && candidate.getBoundingClientRect().bottom <= innerHeight + 2) {
      const id = candidate.dataset.id;
      if (!ended.has(id)) {
        ended.add(id);
        if (id in places.read()) places.edit((kept) => { delete kept[id]; });
      }
      note(candidate, all.length - 1, true);
    }
  }
  if (current !== part) {
    part = current;
    page = -1;
    const { id, name, prev, next } = part.dataset;
    $("where").textContent = name;
    document.title = name;
    history.replaceState(null, "", at(`/r/${id}`));
    $("at-source").href = at(`/r/${id}/source`);
    for (const [link, target] of [["prev", prev], ["next", next]]) {
      // Without a chapter to go to it is a link that cannot be followed, and says so.
      const anchor = $(link);
      if (target) {
        anchor.href = at(`/r/${target}`);
        anchor.removeAttribute("role");
        anchor.removeAttribute("aria-disabled");
      } else {
        anchor.removeAttribute("href");
        anchor.setAttribute("role", "link");
        anchor.setAttribute("aria-disabled", "true");
      }
    }
    showKept();
    $("mark").toggleAttribute("data-marked", "marked" in part.dataset);
    $("mark").setAttribute("aria-pressed", String("marked" in part.dataset));
    for (const [list, entry] of listed(id)) {
      list.querySelector("[aria-current]")?.removeAttribute("aria-current");
      if (entry) {
        entry.setAttribute("aria-current", "page");
        list.scrollTop = entry.offsetTop - list.offsetTop - list.clientHeight / 3;
      }
    }
  }
  if (low !== page) {
    page = low;
    // Two pages side by side: both numbers.
    const pair = low > 0 && Math.round(pages[low - 1].getBoundingClientRect().top) === Math.round(pages[low].getBoundingClientRect().top);
    const shown = `${pair ? `${page}–${page + 1}` : page + 1} / ${pages.length}`;
    $("count").textContent = shown;
    // The name starts with what it shows, for speaking to it, then says it in words.
    $("count").setAttribute("aria-label", pair
      ? tx("js-reader-count-pair", { shown, first: page, second: page + 1, total: pages.length })
      : tx("js-reader-count-one", { shown, page: page + 1, total: pages.length }));
    if (moved) note(part, page, false);
  }
  if (moved) rememberSoon();
  if (root.scrollHeight - scrollY - innerHeight < innerHeight * LOAD_AHEAD[setting("ahead")]) addNext();
  // Scrolling by itself never flings, so the page can change at once.
  if (autoRunning) tidy(); else tidySoon();
}

let queued = false, moved = false;
// How far the reader scrolled, told by the page being read and not by scrollY: a page above that loads
// taller, or a chapter that leaves, changes scrollY while nothing moves on the screen.
let held = null, heldTop = 0, travelled = 0;
function hold() {
  held = part.querySelectorAll(".page")[page];
  heldTop = held.getBoundingClientRect().top;
}
addEventListener("scroll", () => {
  if (queued) return;
  queued = true;
  requestAnimationFrame(() => {
    queued = false;
    if (held.isConnected) travelled += heldTop - held.getBoundingClientRect().top;
    if (Math.abs(travelled) > 12) {
      if (moved && setting("bars") === "hide" && performance.now() > glideUntil) root.classList.toggle("immersed", travelled > 0);
      travelled = 0;
    }
    locate();
    hold();
  });
}, { passive: true });
for (const type of ["wheel", "touchmove", "keydown", "pointerdown"]) addEventListener(type, () => { moved = true; }, { passive: true });

strip.addEventListener("click", (e) => {
  if (swiped) { swiped = false; return; }
  // Another group's copy, or other sources: one step back still leaves the reader.
  const link = e.target.closest("a[href]");
  if (link) {
    if (e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    remember();
    flush(true);
    return location.replace(link.href);
  }
  const button = e.target.closest("button");
  const box = e.target.closest(".page-failed");
  if (button && box) return "retryAll" in button.dataset ? retryAll() : retry(box);
  if (box) return;
  // Paged: a tap on a side turns the page; in the middle it shows or hides the bars.
  if (isPaged()) {
    const box = strip.getBoundingClientRect();
    const at = (e.clientX - box.left) / box.width;
    if (at < 1 / 3) return turn(forward() === "left" ? 1 : -1);
    if (at > 2 / 3) return turn(forward() === "right" ? 1 : -1);
  }
  const step = tapStep(e);
  if (!step) return root.classList.toggle("immersed");
  // Not when the tap was for a button, or stopped the scrolling by itself.
  if (!button && performance.now() - autoStopped > 500) tapScroll(step);
});
/** In the strip, when chosen: 1 for a tap in the lower half of the screen, -1 near the top, 0 in between. */
function tapStep({ clientY }) {
  if (isPaged() || setting("tap") !== "scroll") return 0;
  return clientY > innerHeight / 2 ? 1 : clientY < innerHeight / 4 ? -1 : 0;
}
// Most of a screen, so the last lines read stay in view. A tap during the last one's glide adds to it.
// Step by step from wherever the page is, so a chapter coming or leaving above does not cut it short.
let glideLeft = 0, glideFrame = 0, glideUntil = 0;
function tapScroll(step) {
  const total = glideLeft + step * Math.round(innerHeight * 0.75), start = performance.now();
  const time = matchMedia("(prefers-reduced-motion: reduce)").matches ? 1 : 220;
  let done = 0;
  // Out of the way in both directions: bars that came back would catch the next tap.
  if (setting("bars") === "hide") root.classList.add("immersed");
  glideUntil = start + time + 150;
  const move = (now) => {
    const at = Math.min(1, Math.max(0, (now - start) / time)), to = Math.round(total * (1 - (1 - at) ** 3));
    scrollBy(0, to - done);
    done = to;
    glideLeft = total - to;
    if (at < 1) glideFrame = requestAnimationFrame(move);
  };
  cancelAnimationFrame(glideFrame);
  glideFrame = requestAnimationFrame(move);
}
for (const type of ["wheel", "touchmove"]) addEventListener(type, () => { cancelAnimationFrame(glideFrame); glideLeft = 0; }, { passive: true });
$("mark").onclick = async () => {
  const target = part, isOn = !("marked" in target.dataset);
  try {
    await send(at("/api/chapters"), { ids: [+target.dataset.id], action: isOn ? "bookmark" : "unbookmark" });
    target.toggleAttribute("data-marked", isOn);
    if (target === part) {
      $("mark").toggleAttribute("data-marked", isOn);
      $("mark").setAttribute("aria-pressed", String(isOn));
    }
    tell(isOn ? tx("js-reader-bookmarked") : tx("js-reader-bookmark-removed"));
  } catch { notice(tx("js-reader-failed")); }
};
const showKept = () => {
  if (!part) return;
  $("keep").toggleAttribute("data-device", "device" in part.dataset);
  $("keep").setAttribute("aria-pressed", String("device" in part.dataset));
};
addEventListener("device", showKept);
$("keep").onclick = async () => {
  const id = part.dataset.id;
  $("keep").disabled = true;
  if ("device" in part.dataset) await dropChapters([id]); else await keepChapters([id]);
  $("keep").disabled = false;
};
addEventListener("keydown", (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector("dialog[open]")) return;
  // Keys of one letter or sign can be switched off; Space is not one of them.
  if (setting("letters") === "off" && e.key.length === 1 && e.key !== " ") return;
  if (e.key === "s") return autoRunning ? stopAuto() : startAuto();
  const isPlus = e.key === "+" || e.key === "=";
  if (autoRunning && (e.key === "-" || isPlus)) return changeSpeed(e.key === "-" ? -1 : 1);
  // Any other key takes over.
  if (autoRunning && e.key !== "Shift") stopAuto(); // not text
  if (isPaged() && (e.key === "ArrowRight" || e.key === "ArrowLeft")) {
    e.preventDefault();
    return turn((e.key === "ArrowRight") === (forward() === "right") ? 1 : -1);
  }
  if (e.key === "n" || e.key === "ArrowRight") $("next").click();
  if (e.key === "p" || e.key === "ArrowLeft") $("prev").click();
  if (e.key === "Escape") document.querySelector("#top a").click();
  if (isPlus || e.key === "-") zoomStep(isPlus ? 1 : -1);
  if (e.key === "0") setZoom(1);
  if (e.key === "f" && !$("full").hidden) toggleFull();
  if (e.key === "g") openPage();
  if (e.key === "c") $("count").click();
  if (e.key === "b") $("mark").click();
  if (e.key === "?") $("keys").showModal();
});
// Replace instead of adding history entries, so one step back always leaves the reader.
for (const holder of ["bottom", "toc", "drawer-toc"]) $(holder).addEventListener("click", (e) => {
  const link = e.target.closest("a[href]");
  if (!link || e.ctrlKey || e.metaKey || e.shiftKey) return;
  e.preventDefault();
  remember();
  flush(true);
  location.replace(link.href);
});
// Also when the system closes the app in the background: it is hidden first.
addEventListener("pagehide", () => { remember(); flush(true); });
document.addEventListener("visibilitychange", () => { if (document.hidden) { remember(); flush(true); } });

/* ---- scrolling by itself ---- */
// A steady speed in screens a minute, whatever the refresh rate: each frame moves by the time
// that passed. Touching, scrolling, a key or a dialog hands control back.
const SPEEDS = [2, 4, 6, 10, 16]; // keep in step with the "speed" setting in src/settings.rs
let autoRunning = false, autoStopped = -1000, autoFrame = 0, autoLast = 0, autoY = 0, autoPart = null;
const speed = () => +setting("speed") || 4;
const showSpeed = () => { $("auto-speed").textContent = tx("js-reader-speed", { n: speed() }); };
function startAuto() {
  if (autoRunning || isPaged()) return;
  autoRunning = true;
  moved = true; // progress is saved as with scrolling by hand
  autoY = scrollY;
  autoLast = performance.now();
  autoPart = part;
  $("autoscroll").hidden = false;
  $("auto").setAttribute("aria-pressed", "true");
  showSpeed();
  keepAwake();
  autoFrame = requestAnimationFrame(stepAuto);
}
function stopAuto() {
  if (!autoRunning) return;
  autoRunning = false;
  autoStopped = performance.now();
  cancelAnimationFrame(autoFrame);
  $("autoscroll").hidden = true;
  $("auto").setAttribute("aria-pressed", "false");
  keepAwake();
}
function stepAuto(now) {
  if (!autoRunning) return;
  if (document.querySelector("dialog[open]")) return stopAuto();
  const elapsed = Math.min(now - autoLast, 100); // a frame that came late does not jump
  autoLast = now;
  // Pages that load above move the view; go on from where it is now.
  if (Math.abs(scrollY - autoY) > 2) autoY = scrollY;
  const bottom = root.scrollHeight - innerHeight;
  autoY = Math.min(autoY + (innerHeight * speed() * elapsed) / 60000, bottom);
  scrollTo(0, autoY);
  const isChapterEnd = autoPart && autoPart.getBoundingClientRect().bottom <= innerHeight + 1;
  if (isChapterEnd && setting("autostop") === "chapter") return stopAuto();
  if (autoY >= bottom - 1 && !$("end").hidden) return stopAuto(); // nothing more to read
  if (isChapterEnd) autoPart = part;
  autoFrame = requestAnimationFrame(stepAuto);
}
function changeSpeed(step) {
  const index = Math.max(0, Math.min(SPEEDS.length - 1, SPEEDS.indexOf(speed()) + step));
  const secure = location.protocol === "https:" ? "; secure" : "";
  document.cookie = `mangarove_speed=${SPEEDS[index]}; path=${COOKIE_PATH}; max-age=31536000; samesite=lax${secure}`;
  root.dataset.speed = SPEEDS[index];
  showSpeed();
}
$("auto").onclick = () => (autoRunning ? stopAuto() : startAuto());
$("auto-stop").onclick = stopAuto;
$("auto-slower").onclick = () => changeSpeed(-1);
$("auto-faster").onclick = () => changeSpeed(1);
for (const type of ["wheel", "touchstart"]) addEventListener(type, stopAuto, { passive: true });
addEventListener("pointerdown", (e) => { if (!e.target.closest("#autoscroll, #auto")) stopAuto(); });
addEventListener("setting", ({ detail }) => { if (detail === "speed") showSpeed(); });

/* ---- turning pages, one or two at a time ---- */
const isPaged = () => setting("mode") === "single" || setting("mode") === "double";
/** The side the next page is on: the left when reading right to left. */
const forward = () => (setting("direction") === "ltr" ? "right" : "left");
/** To the next screen of pages, or the one before: each page (or pair) is one screen. */
function turn(step) {
  const tops = [...new Set([...strip.querySelectorAll(".page, .page-failed")].map((p) => Math.round(p.getBoundingClientRect().top)))].sort((a, b) => a - b);
  const target = step > 0 ? tops.find((top) => top > 4) : tops.filter((top) => top < -4).pop();
  moved = true;
  if (target !== undefined) scrollTo(0, scrollY + target);
  else if (step > 0) scrollTo(0, root.scrollHeight); // past the last page: the end, or the next chapter coming
}
// A swipe sideways turns the page: towards the side the next page comes from.
let swipeFrom = null, swiped = false;
strip.addEventListener("pointerdown", (e) => { swiped = false; swipeFrom = isPaged() ? { x: e.clientX, y: e.clientY } : null; });
// Dragging a page image would start the browser's own drag, and the swipe would be lost.
strip.addEventListener("dragstart", (e) => { if (e.target.closest(".page")) e.preventDefault(); });
strip.addEventListener("pointerup", (e) => {
  if (!swipeFrom) return;
  const [dx, dy] = [e.clientX - swipeFrom.x, e.clientY - swipeFrom.y];
  swipeFrom = null;
  if (Math.abs(dx) < 50 || Math.abs(dx) < Math.abs(dy) * 1.5) return;
  swiped = true; // not a tap as well
  // Dragging the page aside brings the next one in from the reading side.
  turn((dx > 0) === (forward() === "left") ? 1 : -1);
});
/** Keeps the page being read in view when the layout changes. */
function keepPage() {
  const current = part?.querySelectorAll(".page, .page-failed")[Math.max(page, 0)];
  if (current) requestAnimationFrame(() => scrollTo(0, scrollY + current.getBoundingClientRect().top));
}

/* ---- on phones: bookmark, keep and full screen in the settings, so the title has room ---- */
const narrow = matchMedia("(width < 40rem)");
const placeActions = () => {
  const home = narrow.matches ? $("reader-actions") : $("bar-actions");
  for (const id of ["mark", "keep", "full"]) if ($(id).parentElement !== home) home.append($(id));
};
placeActions();
narrow.addEventListener("change", placeActions);

/* ---- the settings: one part at a time ---- */
{
  const tabs = [...$("reader-tabs").children];
  const show = (tab) => {
    for (const one of tabs) {
      one.setAttribute("aria-selected", String(one === tab));
      one.tabIndex = one === tab ? 0 : -1;
      $(one.getAttribute("aria-controls")).hidden = one !== tab;
    }
  };
  for (const tab of tabs) tab.onclick = () => show(tab);
  $("reader-tabs").onkeydown = (e) => {
    const seen = tabs.filter((tab) => tab.offsetParent);
    const to = seen[(seen.indexOf(e.target) + { ArrowRight: 1, ArrowLeft: -1 }[e.key] + seen.length) % seen.length];
    if (!to) return;
    e.preventDefault();
    show(to);
    to.focus();
  };
}

/* ---- the first time: what is where ---- */
// Put away once, it is kept in a cookie and the server leaves it out of the page. Devices that put it
// away before it was kept there still have it in localStorage.
if ($("reader-hints")) {
  if (localStorage.getItem("reader-hints")) keep("hints", "seen");
  else {
    $("reader-hints").hidden = false;
    $("hints-done").onclick = () => {
      keep("hints", "seen");
      localStorage.setItem("reader-hints", "seen");
      $("reader-hints").remove();
    };
  }
}

/* ---- keeping the screen on ---- */
// While scrolling by itself, and while reading when chosen: until nothing happened for a while.
const AWAKE_IDLE = 3 * 60000;
let wakeLock = null, isAsking = false, lastActive = Date.now();
async function keepAwake() {
  const wanted = !document.hidden && (autoRunning || (setting("awake") === "on" && Date.now() - lastActive < AWAKE_IDLE));
  try {
    if (wanted && !wakeLock && !isAsking && navigator.wakeLock) {
      isAsking = true;
      wakeLock = await navigator.wakeLock.request("screen");
      wakeLock.addEventListener("release", () => { wakeLock = null; });
    } else if (!wanted && wakeLock) {
      await wakeLock.release();
    }
  } catch { /* not allowed here; reading goes on without it */ }
  isAsking = false;
}
for (const type of ["scroll", "keydown", "pointerdown"]) addEventListener(type, () => { lastActive = Date.now(); if (!wakeLock) keepAwake(); }, { passive: true });
setInterval(keepAwake, 30000);
document.addEventListener("visibilitychange", keepAwake);
addEventListener("setting", ({ detail }) => { if (detail === "awake") keepAwake(); });

/* ---- zoom: wider pages, with the point looked at kept in its place ---- */
// Two fingers zoom the whole screen as the browser does; this is for a double tap, the mouse
// wheel with Ctrl, and the keys.
const ZOOMS = [1, 1.5, 2, 3];
let zoom = 1, baseWidth = 0, wheelSum = 0;
function pageAt(y) {
  for (const candidate of strip.querySelectorAll(".page")) {
    const box = candidate.getBoundingClientRect();
    if (box.top <= y && box.bottom > y) return candidate;
  }
  return null;
}
function setZoom(next, x = innerWidth / 2, y = innerHeight / 2) {
  // Paged pages fit the screen; two fingers still zoom it.
  if (isPaged() && next > 1) return;
  next = Math.min(ZOOMS[ZOOMS.length - 1], Math.max(1, next));
  if (next === zoom) return;
  const target = pageAt(y);
  const before = target?.getBoundingClientRect();
  if (zoom === 1) baseWidth = strip.getBoundingClientRect().width;
  zoom = next;
  strip.classList.toggle("zoomed", zoom > 1);
  strip.style.width = zoom > 1 ? `${baseWidth * zoom}px` : "";
  if (before) {
    const after = target.getBoundingClientRect();
    scrollTo(scrollX + after.left + ((x - before.left) / before.width) * after.width - x,
      scrollY + after.top + ((y - before.top) / before.height) * after.height - y);
  }
  hold(); // zooming is not scrolling down: the bars stay
  locate();
}
function zoomStep(step, x, y) {
  const next = step > 0 ? ZOOMS.find((level) => level > zoom) : ZOOMS.filter((level) => level < zoom).pop();
  if (next !== undefined) setZoom(next, x, y);
}
strip.addEventListener("dblclick", (e) => {
  if (e.target.closest(".page-failed") || tapStep(e)) return;
  setZoom(zoom > 1 ? 1 : 2, e.clientX, e.clientY);
});
addEventListener("wheel", (e) => {
  if (!e.ctrlKey) return;
  e.preventDefault(); // not the browser's zoom, which loses the place
  wheelSum += e.deltaY;
  if (Math.abs(wheelSum) < 40) return;
  zoomStep(wheelSum < 0 ? 1 : -1, e.clientX, e.clientY);
  wheelSum = 0;
}, { passive: false });

/* ---- full screen ---- */
$("full").hidden = !document.fullscreenEnabled;
const toggleFull = () => (document.fullscreenElement ? document.exitFullscreen() : root.requestFullscreen()).catch(() => {});
$("full").onclick = toggleFull;
document.addEventListener("fullscreenchange", () => $("full").setAttribute("aria-pressed", String(!!document.fullscreenElement)));

/* ---- one page: go to it, save it, share it ---- */
let jumpHold = null; // the page gone to, kept in place while pages above it load
const shownPages = () => part.querySelectorAll(".page");
function pageSource(number) {
  const shown = shownPages()[number];
  const src = failed.get(shown)?.src || shown.dataset.src || shown.getAttribute("src");
  // The original: no smaller copy, nothing cut off.
  const url = new URL(src, location.href);
  for (const name of ["q", "t", "retry"]) url.searchParams.delete(name);
  return url.href;
}
let pageFile = null;
function fileOfPage() {
  const number = page;
  const title = document.querySelector("#top h1").textContent;
  return fetch(pageSource(number)).then(async (reply) => {
    if (!reply.ok) throw new Error(reply.status);
    const blob = await reply.blob();
    const kind = (blob.type.split("/")[1] || "jpg").replace("jpeg", "jpg");
    const name = `${title} - ${part.dataset.name} - ${number + 1}`.replace(/[\\/:*?"<>|]+/g, " ").trim();
    return new File([blob], `${name}.${kind}`, { type: blob.type });
  });
}
const canShareFiles = !!navigator.canShare && navigator.canShare({ files: [new File([""], "page.jpg", { type: "image/jpeg" })] });
// The drawer opens at the chapter being read, with where in it.
$("count").addEventListener("click", () => {
  $("drawer-where").textContent = part ? tx("js-reader-drawer-where", { name: part.dataset.name, page: page + 1, total: shownPages().length }) : "";
  // Focus on the chapter being read, not on the first button: Tab and the keys go on from there.
  requestAnimationFrame(() => {
    const current = $("drawer-toc").querySelector("[aria-current]");
    current?.scrollIntoView({ block: "center" });
    current?.focus({ preventScroll: true });
  });
});
function openPage() {
  document.querySelector("dialog[open]")?.close();
  fillPage();
  $("page").showModal();
}
document.addEventListener("click", (e) => { if (e.target.closest("[data-open=page]")) fillPage(); });
function fillPage() {
  const field = $("jump-to");
  field.max = shownPages().length;
  field.value = page + 1;
  $("jump-label").textContent = tx("js-reader-go-to-page", { total: shownPages().length });
  $("page-share").hidden = !canShareFiles;
  $("page-error").hidden = true;
  // Fetched now, as sharing has to follow the tap closely.
  pageFile = null;
  if (canShareFiles) { pageFile = fileOfPage(); pageFile.catch(() => {}); }
  setTimeout(() => field.select());
}
$("jump").addEventListener("submit", (e) => {
  e.preventDefault();
  const wanted = Math.round(+$("jump-to").value);
  if (!wanted) return;
  const number = Math.min(shownPages().length, Math.max(1, wanted)) - 1;
  $("page").close();
  jumpTo(shownPages()[number]);
});
function jumpTo(target) {
  moved = true;
  jumpHold = target;
  jumpHold.classList.add("urgent");
  pump();
  scrollTo(scrollX, scrollY + jumpHold.getBoundingClientRect().top);
}
new ResizeObserver(() => { if (jumpHold) scrollTo(scrollX, scrollY + jumpHold.getBoundingClientRect().top); }).observe(strip);
for (const type of ["wheel", "touchstart", "keydown", "pointerdown"]) addEventListener(type, () => { jumpHold = null; }, { passive: true, capture: true });
async function pageAction(use) {
  $("page-error").hidden = true;
  try {
    pageFile ||= fileOfPage();
    await use(await pageFile);
  } catch (error) {
    pageFile = null;
    if (error?.name !== "AbortError") $("page-error").hidden = false; // not text
  }
}
$("page-save").onclick = () => pageAction((file) => {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(file);
  link.download = file.name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
});
$("page-share").onclick = () => pageAction((file) => navigator.share({ files: [file], title: file.name }));

/* ---- width and gap of this title ---- */
// Kept in a cookie of their own, so the server sends the reader with them already in place.
const LAYOUTS_KEPT = 60;
// Kept for one title, in this order (src/settings.rs PER_TITLE).
const OWN = ["width", "gap", "mode", "direction"];
const ownLayout = $("own-layout");
const cookieValue = (name) => document.cookie.split("; ").find((c) => c.startsWith(`${name}=`))?.split(/=(.*)/s)[1];
function saveLayout() {
  const title = ownLayout.dataset.title;
  const kept = (cookieValue("mangarove_layout") || "").split(".").filter((entry) => entry && entry.split("-")[0] !== title);
  if (ownLayout.checked) kept.unshift([title, ...OWN.map((name) => root.dataset[name])].join("-"));
  const value = kept.slice(0, LAYOUTS_KEPT).join(".");
  const secure = location.protocol === "https:" ? "; secure" : "";
  document.cookie = `mangarove_layout=${value}; path=${COOKIE_PATH}; max-age=${value ? 31536000 : 0}; samesite=lax${secure}`;
  markChanged();
}
// Before web/nav.js, which would keep the choice for every title.
document.addEventListener("change", (e) => {
  const field = e.target;
  if (!ownLayout || !field.closest("#settings-form")) return;
  if (field === ownLayout) {
    e.stopPropagation();
    if (!ownLayout.checked) {
      // Back to the general choice.
      const defaults = ownLayout.dataset.defaults.split("-");
      OWN.forEach((name, i) => {
        root.dataset[name] = cookieValue(`mangarove_${name}`) || defaults[i];
        const choice = field.form.querySelector(`[name="${name}"][value="${root.dataset[name]}"]`);
        if (choice) choice.checked = true;
      });
    }
    saveLayout();
    dispatchEvent(new CustomEvent("setting", { detail: "width" }));
  } else if (ownLayout.checked && OWN.includes(field.name)) {
    e.stopPropagation();
    root.dataset[field.name] = field.value;
    saveLayout();
    dispatchEvent(new CustomEvent("setting", { detail: field.name }));
  }
}, true);

/* ---- start ---- */
history.scrollRestoration = "manual";
const first = parts()[0];
const firstPages = () => first.querySelectorAll(".page");
// Progress made without a connection is newer than what the server put in the page.
const offlineProgress = unsent.read()[first.dataset.id];
let start = offlineProgress && !offlineProgress.read ? offlineProgress.page : +first.dataset.start;
// The exact place, unless the server knows of a later page because reading went on elsewhere.
const kept = places.read()[first.dataset.id];
const isKept = !!kept && kept.page >= start && kept.page < firstPages().length;
if (isKept) start = kept.page;
start = Math.min(start, firstPages().length - 1);
for (const image of [...firstPages()].slice(start, start + 2)) image.classList.add("urgent");
if (start > 0 || (isKept && kept.offset > 0)) {
  // Pages above may still change height as they load, so keep the place until the reader scrolls.
  // Paged, a page is one screen: its top.
  const anchor = isKept && !isPaged() ? innerHeight / 2 : 0;
  const offset = isKept && !isPaged() ? kept.offset : 0;
  const settle = () => {
    if (moved || !first.isConnected) return watcher.disconnect();
    const box = firstPages()[start].getBoundingClientRect();
    scrollTo(0, scrollY + box.top + offset * box.height - anchor);
  };
  const watcher = new ResizeObserver(settle);
  watcher.observe(strip);
  settle();
}
adopt(first);
locate();
hold();
