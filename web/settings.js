"use strict";
// Settings: search through them. A section whose name matches shows whole; otherwise only the
// settings in it that match, and sections without any are left out.
const search = document.getElementById("settings-search");
const words = (text) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
const sections = [...document.querySelectorAll(".settings-section")];
// One setting: a group of choices, a row of the menu, or a paragraph block marked as one.
const units = (section) => [...section.querySelectorAll("fieldset, li[data-key], [data-unit]")];
// Each part starts folded. The one an address points at opens, as do the ones searching finds,
// and after a reload (saving some settings reloads) the ones that were open.
const OPEN_KEY = "mangarove-settings-open";
const remember = () => sessionStorage.setItem(OPEN_KEY, JSON.stringify(sections.filter((s) => s.open).map((s) => s.id)));
if (performance.getEntriesByType("navigation")[0]?.type === "reload") {
  const open = JSON.parse(sessionStorage.getItem(OPEN_KEY) || "[]");
  for (const section of sections) if (open.includes(section.id)) section.open = true;
}
const openFromAddress = () => {
  const id = decodeURIComponent(location.hash.slice(1));
  const target = id ? document.getElementById(id) : null;
  const section = target?.closest(".settings-section");
  if (!section) return;
  section.open = true;
  target.scrollIntoView();
};
openFromAddress();
addEventListener("hashchange", openFromAddress);
// A section chip for the address already shown changes nothing, so it opens its section itself.
for (const chip of document.querySelectorAll('nav[aria-label="Sections"] a')) {
  chip.addEventListener("click", () => { const section = document.getElementById(chip.hash.slice(1)); if (section) section.open = true; });
}
for (const section of sections) section.addEventListener("toggle", () => { if (!searching) remember(); });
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
document.getElementById("import")?.addEventListener("change", async (e) => {
  const chosen = e.target.files[0];
  e.target.value = "";
  if (!chosen) return;
  let file;
  try { file = JSON.parse(await chosen.text()); } catch { file = null; }
  if (file?.mangarove !== "settings" || typeof file.automation !== "object") return notice("This is not a settings file of Mangarove.");
  if (file.format > EXPORT_FORMAT) return notice("This file comes from a newer Mangarove. Update this one first.");
  if (!(await sure("Replace the settings of this device and of automation with the ones in this file?", "Replace"))) return;
  try {
    await send(at("/api/automation"), file.automation);
  } catch {
    return notice("The automation settings in this file were not accepted, so nothing was changed.");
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
    notice("That did not work. Show private categories first, then try again.");
  }
};
document.getElementById("pin-form")?.addEventListener("submit", (e) => {
  e.preventDefault();
  const pin = e.target.elements.pin.value.trim();
  if (pin) savePin(pin);
});
document.getElementById("pin-remove")?.addEventListener("click", async () => {
  if (await sure("Show private categories without a PIN from now on?", "Remove PIN")) savePin("");
});

/* ---- Komga and Kavita: scan now ---- */
document.getElementById("scan-now")?.addEventListener("click", async (e) => {
  e.currentTarget.disabled = true;
  try { await send(at("/api/library-scan"), {}); } catch { /* the line above the button says what went wrong */ }
  location.reload();
});

/* ---- Trackers: signing in and out; Suwayomi keeps the sign ins ---- */
const signTracker = async (body) => {
  const reply = await fetch(at("/api/trackers"), { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
  if (!reply.ok) throw new Error(reply.status === 502 ? await reply.text() : "That did not work. Please try again.");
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
    const state = { redirectUrl: location.origin + at("/trackers/signed-in"), clientName: "Mangarove", trackerId: tracker, trackerName: row.dataset.name };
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
    const { trackerId } = JSON.parse(new URL(location.href).searchParams.get("state") || "{}");
    try {
      await signTracker({ op: "oauth", tracker: +trackerId, callback: location.href });
      location.replace(at("/settings#trackers"));
    } catch (error) {
      callback.textContent = `${error.message} `;
      const back = document.createElement("a");
      back.href = at("/settings#trackers");
      back.className = "underline";
      back.textContent = "Back to Settings";
      callback.append(back);
    }
  })();
}
