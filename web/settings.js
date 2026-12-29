"use strict";
// Settings: search through them. A section whose name matches shows whole; otherwise only the
// settings in it that match, and sections without any are left out.
const search = document.getElementById("settings-search");
const words = (text) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
const sections = [...document.querySelectorAll(".settings-section")];
// One setting: a group of choices, a row of the menu, or a paragraph block marked as one.
const units = (section) => [...section.querySelectorAll("fieldset, li[data-key], [data-unit]")];
// A list of parts: each opens as a page of its own, with its name in the address, so Back and a
// reload work as on any page. An address may also point at something inside one.
const main = document.querySelector("main");
let listTop = 0;
const showPart = () => {
  const id = decodeURIComponent(location.hash.slice(1));
  const target = id ? document.getElementById(id) : null;
  const part = target?.closest(".settings-section");
  const was = main.hasAttribute("data-part");
  main.toggleAttribute("data-part", !!part);
  for (const section of sections) {
    section.toggleAttribute("data-current", section === part);
    section.open = section === part;
  }
  if (part && target !== part) target.scrollIntoView();
  else if (part || was) scrollTo(0, part ? 0 : listTop);
};
showPart();
addEventListener("popstate", showPart);
addEventListener("hashchange", showPart);
document.addEventListener("click", (e) => {
  const head = e.target.closest(".settings-section > summary");
  if (!head || searching) return;
  e.preventDefault();
  if (!main.hasAttribute("data-part")) {
    listTop = scrollY;
    history.pushState({ fromList: true }, "", `#${head.parentElement.id}`);
  } else if (history.state?.fromList) {
    return history.back();
  } else {
    history.replaceState(history.state, "", location.pathname + location.search);
  }
  showPart();
});
let searching = null; // which parts were open before a search, to fold the rest again after it
search?.addEventListener("input", () => {
  const wanted = words(search.value);
  if (wanted.length && !searching) searching = new Set(sections.filter((s) => s.open));
  if (!wanted.length && searching) {
    for (const section of sections) section.open = searching.has(section);
    searching = null;
  }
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
    if (wanted.length) section.open = any;
    if (any) shown++;
  }
  document.getElementById("settings-none").hidden = shown > 0;
});

/* ---- saved data: carry settings to another device or another Mangarove ---- */
const EXPORT_FORMAT = 1;
const deviceCookies = () => Object.fromEntries(document.cookie.split("; ").filter((c) => c.startsWith("mangarove_")).map((c) => c.split(/=(.*)/s)));
document.getElementById("export")?.addEventListener("click", (e) => {
  const file = {
    mangarove: "settings", format: EXPORT_FORMAT, made: new Date().toISOString(),
    automation: JSON.parse(e.currentTarget.dataset.automation), device: deviceCookies(),
  };
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([JSON.stringify(file, null, 2)], { type: "application/json" }));
  link.download = `mangarove-settings-${file.made.slice(0, 10)}.json`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
});
document.getElementById("setup-again")?.addEventListener("click", async () => {
  try { await send(at("/api/setup/again"), {}); location.reload(); } catch { notice(tx("js-common-failed")); }
});
document.getElementById("import")?.addEventListener("change", async (e) => {
  const chosen = e.target.files[0];
  e.target.value = "";
  if (!chosen) return;
  let file;
  try { file = JSON.parse(await chosen.text()); } catch { file = null; }
  if (file?.mangarove !== "settings" || typeof file.automation !== "object") return notice(tx("js-settings-import-not-settings"));
  if (file.format > EXPORT_FORMAT) return notice(tx("js-settings-import-newer"));
  if (!(await sure(tx("js-settings-import-confirm"), tx("js-settings-import-replace")))) return;
  try {
    await send(at("/api/automation"), file.automation);
  } catch {
    return notice(tx("js-settings-import-refused"));
  }
  // Only settings of Mangarove, with values that cannot break the cookie.
  const secure = location.protocol === "https:" ? "; secure" : "";
  for (const [name, value] of Object.entries(file.device ?? {})) {
    if (/^mangarove_[a-z_]+$/.test(name) && /^[\w.,:%+-]*$/.test(String(value))) {
      document.cookie = `${name}=${value}; path=${COOKIE_PATH}; max-age=31536000; samesite=lax${secure}`;
    }
  }
  location.reload();
});

/* ---- the PIN that private categories ask for ---- */
const savePin = async (pin) => {
  try {
    await send(at("/api/privacy"), { op: "pin", pin });
    location.reload();
  } catch {
    notice(tx("js-settings-pin-failed"));
  }
};
document.getElementById("pin-form")?.addEventListener("submit", (e) => {
  e.preventDefault();
  const pin = e.target.elements.pin.value.trim();
  if (pin) savePin(pin);
});
document.getElementById("pin-remove")?.addEventListener("click", async () => {
  if (await sure(tx("js-settings-pin-remove-confirm"), tx("js-settings-pin-remove"))) savePin("");
});

/* ---- Komga and Kavita: scan now ---- */
document.getElementById("scan-now")?.addEventListener("click", async (e) => {
  e.currentTarget.disabled = true;
  try { await send(at("/api/library-scan"), {}); } catch { /* the line above the button says what went wrong */ }
  location.reload();
});

/* ---- Trackers: signing in and out; Suwayomi keeps the sign ins ---- */
const signTracker = async (body) => {
  const reply = await post(at("/api/trackers"), body);
  if (!reply.ok) throw new Error(reply.status === 502 ? await reply.text() : tx("js-common-failed"));
};
const trackers = document.getElementById("trackers-list");
trackers?.addEventListener("click", async (e) => {
  const row = e.target.closest("li[data-tracker]");
  const button = e.target.closest("button[data-tracker-auth], button[data-tracker-logout]");
  if (!row || !button) return;
  const tracker = +row.dataset.tracker;
  if ("trackerAuth" in button.dataset) {
    // As Suwayomi's own web interface does: the tracker's site sends the browser back through
    // Suwayomi's page to the address in `state`, with the sign in.
    // A random value this tab keeps: the page it comes back to only signs in when it matches, so
    // a link from elsewhere cannot sign the trackers in to someone else's account.
    const nonce = crypto.randomUUID();
    sessionStorage.setItem("tracker-nonce", nonce);
    const state = { redirectUrl: location.origin + at("/trackers/signed-in"), clientName: "Mangarove", trackerId: tracker, trackerName: row.dataset.name, nonce };
    location.href = `${button.dataset.trackerAuth}&state=${encodeURIComponent(JSON.stringify(state))}`;
    return;
  }
  button.disabled = true;
  try { await signTracker({ op: "logout", tracker }); location.reload(); }
  catch (error) { button.disabled = false; notice(error.message); }
});
trackers?.addEventListener("submit", async (e) => {
  e.preventDefault();
  const row = e.target.closest("li[data-tracker]"), form = new FormData(e.target);
  const button = e.target.querySelector("button");
  button.disabled = true;
  try {
    await signTracker({ op: "login", tracker: +row.dataset.tracker, username: form.get("username"), password: form.get("password") });
    location.reload();
  } catch (error) {
    button.disabled = false;
    notice(error.message);
  }
});
// Back from a tracker's site: the address holds the sign in, for Suwayomi only.
const callback = document.getElementById("tracker-callback");
if (callback) {
  (async () => {
    let state = {};
    try { state = JSON.parse(new URL(location.href).searchParams.get("state") || "{}"); } catch { state = {}; }
    const kept = sessionStorage.getItem("tracker-nonce");
    sessionStorage.removeItem("tracker-nonce");
    try {
      if (!kept || state.nonce !== kept) throw new Error(tx("js-settings-tracker-not-ours"));
      await signTracker({ op: "oauth", tracker: +state.trackerId, callback: location.href });
      location.replace(at("/settings#trackers"));
    } catch (error) {
      callback.textContent = `${error.message} `;
      const back = document.createElement("a");
      back.href = at("/settings#trackers");
      back.className = "underline";
      back.textContent = tx("js-settings-back");
      callback.append(back);
    }
  })();
}

/* ---- titles hidden from browsing: shown again one by one (src/pages/settings.rs) ---- */
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-unhide]");
  if (!button) return;
  button.disabled = true;
  try {
    await send(at("/api/browse/hide"), { id: +button.dataset.unhide, hidden: false });
    button.closest("li").remove();
    const count = document.querySelector("[data-hidden-count]");
    const left = document.querySelectorAll("[data-unhide]").length;
    if (count) count.textContent = tx("js-settings-hidden-count", { count: left });
    if (!left) {
      count?.closest("details").querySelector("ul")?.remove();
      count?.remove();
      document.querySelector("[data-hidden-none]").hidden = false;
    }
  } catch {
    button.disabled = false;
    notice(tx("js-browse-failed"));
  }
});

/* ---- themes and patterns in small, and as large as the screen (src/ui.rs theme_cards, look_dialog) ---- */
if (document.getElementById("look")) {
  const form = document.getElementById("settings-form"), look = document.getElementById("look"), pages = document.getElementById("look-pages");
  const accents = form.querySelector("input[name=accent]"), patterns = document.getElementById("look-pattern");
  const chosen = (name) => form.querySelector(`input[name=${name}]:checked`);
  const choose = (name, value) => {
    const field = name === "accent" ? accents : form.querySelector(`input[name=${name}][value=${value}]`);
    if (name === "accent" ? field.value === value : field.checked) return;
    if (name === "accent") field.value = value; else field.checked = true;
    field.dispatchEvent(new Event("change", { bubbles: true }));
  };
  const mark = () => {
    const theme = chosen("theme")?.value;
    for (const dot of form.querySelectorAll("[data-theme-accent]")) {
      const card = dot.closest("[data-card]")?.dataset.card; // none: your own, for any theme
      dot.setAttribute("aria-pressed", String((card ?? theme) === theme && dot.dataset.themeAccent === accents.value));
      if (card) dot.tabIndex = card === theme ? 0 : -1;
    }
  };
  addEventListener("setting", ({ detail }) => { if (detail === "theme" || detail === "accent") mark(); });
  // The one chosen is in sight when this part opens.
  const show = () => {
    for (const strip of form.querySelectorAll(".cards")) {
      const card = strip.querySelector("input:checked")?.closest("[data-card]");
      if (card) strip.scrollLeft = card.offsetLeft - strip.offsetLeft - (strip.clientWidth - card.offsetWidth) / 2;
    }
  };
  document.getElementById("device").addEventListener("toggle", show);
  show();

  let accent = "", page = 0;
  const all = [...pages.children];
  const turnTo = (index, isSmooth) => pages.scrollTo({ left: index * pages.clientWidth, behavior: isSmooth && !matchMedia("(prefers-reduced-motion: reduce)").matches ? "smooth" : "instant" });
  const paint = () => {
    // One's own accent has no dot: the page's shade of it.
    const dot = look.querySelector(`[data-look-accent="${accent}"] .swatch`);
    look.style.setProperty("--chosen", dot ? getComputedStyle(dot).backgroundColor : getComputedStyle(document.documentElement).getPropertyValue("--chosen"));
    look.dataset.pattern = patterns.value;
    for (const button of look.querySelectorAll("[data-look-accent]")) button.setAttribute("aria-pressed", String(button.dataset.lookAccent === accent));
  };
  const name = () => {
    page = Math.max(0, Math.min(all.length - 1, Math.round(pages.scrollLeft / (pages.clientWidth || 1))));
    document.getElementById("look-name").textContent = all[page].dataset.name;
    look.querySelector("[data-look-step='-1']").disabled = page === 0;
    look.querySelector("[data-look-step='1']").disabled = page === all.length - 1;
  };
  let isFilled = false;
  /** Titles of the library, as the previews are to look like one's own. */
  const fill = async () => {
    if (isFilled) return;
    isFilled = true;
    try {
      const titles = (await (await fetch(at("/api/find"))).json()).filter((entry) => entry.id);
      for (const section of all) {
        section.querySelector("[data-sample-name]").textContent = titles[0]?.name ?? "";
        section.querySelectorAll("[data-sample]").forEach((sample, i) => {
          if (!titles[i]) return;
          sample.querySelector("[data-sample-name]").textContent = titles[i].name;
          sample.querySelector(".cover").prepend(Object.assign(document.createElement("img"), { src: at(`/cover/${titles[i].id}`), alt: "", loading: "lazy", className: "size-full object-cover" }));
        });
      }
    } catch { isFilled = false; } // the plain shapes do
  };
  form.addEventListener("click", (e) => {
    const dot = e.target.closest("[data-theme-accent]"), open = e.target.closest("[data-look]");
    if (dot) {
      const card = dot.closest("[data-card]");
      if (card) choose("theme", card.dataset.card);
      choose("accent", dot.dataset.themeAccent);
    }
    if (!open) return;
    const theme = open.dataset.look === "theme" ? open.dataset.value : chosen("theme").value;
    accent = accents.value;
    patterns.value = open.dataset.look === "pattern" ? open.dataset.value : chosen("pattern").value;
    look.showModal();
    paint();
    turnTo(all.findIndex((section) => section.dataset.theme === theme));
    name();
    pages.focus({ preventScroll: true });
    fill();
  });
  pages.addEventListener("scroll", name, { passive: true });
  addEventListener("resize", () => { if (look.open) turnTo(page); });
  patterns.addEventListener("change", paint);
  look.addEventListener("click", (e) => {
    const step = e.target.closest("[data-look-step]"), dot = e.target.closest("[data-look-accent]");
    if (step) turnTo(page + +step.dataset.lookStep, true);
    if (dot) { accent = dot.dataset.lookAccent; paint(); }
    if (!e.target.closest("#look-use")) return;
    choose("theme", all[page].dataset.theme);
    choose("accent", accent);
    choose("pattern", patterns.value);
    look.close();
    show();
  });
  pages.addEventListener("keydown", (e) => {
    const way = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (way) { e.preventDefault(); turnTo(Math.max(0, Math.min(all.length - 1, page + way)), true); }
  });
}
