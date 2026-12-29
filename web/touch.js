"use strict";
// Touch screens: a row swiped to the left is marked read, or unread again; and in the app on the
// home screen, which has no way to load a page again, pulling the page down asks for what is new.
{
  const ENOUGH = 72, MOST = 112, SLOP = 10;
  const EDGE = 24; // from the edge of the screen a swipe is the phone's own way back
  const onlyUnread = !!document.querySelector("[data-only-unread]");
  let swipe = null, swipedAt = 0;

  const mark = async (row, isRead) => {
    await change(row.dataset.swipe.split(",").map(Number), isRead ? "read" : "unread");
    row.toggleAttribute("data-read", isRead);
    // On Updates the row holds several chapters.
    for (const id of row.dataset.swipe.split(",")) for (const link of row.querySelectorAll(`a[href$="/r/${id}"]`)) link.toggleAttribute("data-read", isRead);
    row.querySelector("[data-toggle=read]")?.setAttribute("aria-pressed", String(isRead));
    if (onlyUnread) row.hidden = isRead;
  };
  const turn = async (row) => {
    const isRead = !("read" in row.dataset);
    try {
      await mark(row, isRead);
      tell(tx(isRead ? "js-title-done-read" : "js-title-done-unread", { name: row.dataset.name }), true, () => mark(row, !isRead));
    } catch { notice(tx("js-common-failed")); }
  };

  document.addEventListener("pointerdown", (e) => {
    swipe = null;
    const row = e.target.closest("[data-swipe]");
    if (!row || e.pointerType !== "touch" || !e.isPrimary || document.body.classList.contains("selecting") || e.clientX < EDGE || e.clientX > innerWidth - EDGE) return;
    swipe = { row, x: e.clientX, y: e.clientY, isOn: false };
  });
  document.addEventListener("pointermove", (e) => {
    if (!swipe || !e.isPrimary) return;
    const dx = e.clientX - swipe.x, dy = e.clientY - swipe.y;
    if (!swipe.isOn) {
      if (Math.abs(dy) > SLOP && Math.abs(dy) > Math.abs(dx)) { swipe = null; return; } // scrolling
      if (dx > -SLOP) return;
      swipe.isOn = true;
      swipe.row.classList.add("swiping");
    }
    swipe.row.style.translate = `${Math.max(-MOST, Math.min(0, dx))}px`;
    swipe.row.classList.toggle("armed", dx <= -ENOUGH);
  });
  const end = (e) => {
    if (!swipe?.isOn) { swipe = null; return; }
    const { row } = swipe;
    swipe = null;
    swipedAt = Date.now();
    if (e.type === "pointerup" && row.classList.contains("armed")) turn(row);
    row.classList.remove("swiping", "armed");
    row.style.translate = "";
  };
  document.addEventListener("pointerup", end);
  document.addEventListener("pointercancel", end);
  // A swipe that ends on a link is no tap on it.
  document.addEventListener("click", (e) => {
    if (Date.now() - swipedAt < 300 && e.target.closest("[data-swipe]")) { e.preventDefault(); e.stopPropagation(); }
  }, true);

  const button = () => document.querySelector("[data-refresh-work], [data-check=run]");
  if (button() && (navigator.standalone || matchMedia("(display-mode: standalone)").matches)) {
    const FAR = 64; // how far the sign comes down to count
    document.documentElement.style.overscrollBehaviorY = "contain"; // Android's own pull loads the page again
    const sign = document.createElement("div");
    sign.id = "pull";
    sign.className = "pointer-events-none fixed inset-x-0 top-[env(safe-area-inset-top)] z-20 mx-auto grid size-11 place-items-center rounded-full border border-line bg-raised text-muted shadow-lg data-armed:border-brand data-armed:text-highlight";
    sign.setAttribute("aria-hidden", "true");
    sign.hidden = true;
    sign.append(button().querySelector("svg").cloneNode(true));
    document.body.append(sign);
    let from = null;
    const down = (e) => (e.touches[0].clientY - from) / 2.5;
    addEventListener("touchstart", (e) => {
      const isFree = scrollY <= 0 && e.touches.length === 1 && !document.querySelector("dialog[open]") && !document.body.classList.contains("selecting");
      from = isFree && button() ? e.touches[0].clientY : null;
    }, { passive: true });
    addEventListener("touchmove", (e) => {
      if (from === null) return;
      if (scrollY > 0 || e.touches.length > 1) { from = null; sign.hidden = true; return; }
      const way = Math.min(down(e), FAR + 16);
      sign.hidden = way < 8;
      sign.style.translate = `0 ${way - 44}px`;
      sign.firstChild.style.rotate = `${way * 4}deg`;
      sign.toggleAttribute("data-armed", way >= FAR);
    }, { passive: true });
    for (const type of ["touchend", "touchcancel"]) addEventListener(type, () => {
      const isMeant = type === "touchend" && from !== null && sign.hasAttribute("data-armed");
      from = null;
      sign.hidden = true;
      sign.removeAttribute("data-armed");
      if (isMeant) button()?.click();
    });
  }
}
