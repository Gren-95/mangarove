"use strict";
// Settings: search through them. A section whose name matches shows whole; otherwise only the
// settings in it that match, and sections without any are left out.
const search = document.getElementById("settings-search");
const words = (text) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
const sections = [...document.querySelectorAll(".settings-section")];
// One setting: a group of choices, a row of the menu, or a paragraph block marked as one.
const units = (section) => [...section.querySelectorAll("fieldset, li[data-key], [data-unit]")];
search?.addEventListener("input", () => {
  const wanted = words(search.value);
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
    await send("/api/automation", file.automation);
  } catch {
    return notice("The automation settings in this file were not accepted, so nothing was changed.");
  }
  // Only settings of Mangarove, with values that cannot break the cookie.
  const secure = location.protocol === "https:" ? "; secure" : "";
  for (const [name, value] of Object.entries(file.device ?? {})) {
    if (/^mangarove_[a-z_]+$/.test(name) && /^[\w.,:%+-]*$/.test(String(value))) {
      document.cookie = `${name}=${value}; path=/; max-age=31536000; samesite=lax${secure}`;
    }
  }
  location.reload();
});

/* ---- the PIN that private categories ask for ---- */
const savePin = async (pin) => {
  try {
    await send("/api/privacy", { op: "pin", pin });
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

/* ---- e-ink: it changes the theme, the way pages follow each other and the quality, unless chosen ---- */
addEventListener("setting", ({ detail }) => { if (detail === "eink") location.reload(); });

/* ---- KOReader sync, through Suwayomi ---- */
const kosync = async (body) => {
  const reply = await fetch("/api/kosync", { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
  if (!reply.ok) throw new Error((reply.status === 400 && (await reply.text())) || "That did not work. Please try again.");
};
const kosyncError = (error) => {
  const line = document.getElementById("kosync-error");
  line.textContent = error.message;
  line.hidden = false;
};
document.getElementById("kosync-form")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  const form = new FormData(e.target);
  const button = e.target.querySelector("button");
  button.disabled = true;
  try {
    await kosync({ op: "connect", server: form.get("server"), user: form.get("user"), password: form.get("password") });
    location.reload();
  } catch (error) {
    kosyncError(error);
    button.disabled = false;
  }
});
document.getElementById("kosync-logout")?.addEventListener("click", async () => {
  try { await kosync({ op: "logout" }); location.reload(); } catch (error) { kosyncError(error); }
});
document.getElementById("kosync")?.addEventListener("change", async (e) => {
  if (!e.target.name?.startsWith("ko-")) return;
  const chosen = (name) => document.querySelector(`#kosync input[name=${name}]:checked`)?.value;
  try {
    await kosync({ op: "rules", forward: chosen("ko-forward"), backward: chosen("ko-backward"), checksum: chosen("ko-checksum") });
    document.getElementById("kosync-error").hidden = true;
  } catch (error) { kosyncError(error); }
});
