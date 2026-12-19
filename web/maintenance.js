"use strict";
// Maintenance: backups, clearing caches, the version, and covers.
const OWN = { "x-mangarove": "1" };
const say = (id, text, isBad = false) => {
  const line = document.getElementById(id);
  line.textContent = text;
  line.classList.toggle("text-highlight", isBad);
  line.hidden = !text;
};
// size() comes from web/offline.js, which every page has.

/* ---- making a backup: straight to this device as a download ---- */
actions.backupMake = async () => {
  const flags = {};
  for (const box of document.querySelectorAll("[data-flag]")) flags[box.dataset.flag] = box.checked;
  say("backup-state", "Making the backup. With a large library this can take a minute.");
  let reply;
  try {
    reply = await fetch(at("/api/maintenance/backup"), { method: "POST", cache: "no-store", headers: { ...OWN, "content-type": "application/json" }, body: JSON.stringify(flags) });
  } catch {
    reply = null;
  }
  if (!reply?.ok) {
    say("backup-state", "The backup could not be made. Suwayomi may be busy or down. Please try again.", true);
    return;
  }
  const name = (reply.headers.get("content-disposition") ?? "").match(/filename="([^"]+)"/)?.[1] ?? "suwayomi-backup.tachibk";
  const file = await reply.blob();
  // A link to the file in memory: nothing is stored by the browser or left on the server.
  const link = Object.assign(document.createElement("a"), { href: URL.createObjectURL(file), download: name });
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(link.href), 60000);
  say("backup-state", `Backup made: ${name}, ${size(file.size)}. Keep it somewhere safe.`);
};

/* ---- checking a backup file, then restoring it after a warning ---- */
const picker = document.getElementById("backup-file");
const restoreStart = document.getElementById("restore-start");
let chosenFile = null;
const upload = (url, file) => fetch(url, { method: "POST", cache: "no-store", headers: { ...OWN, "content-type": "application/octet-stream" }, body: file });

picker?.addEventListener("change", async () => {
  chosenFile = null;
  restoreStart.hidden = true;
  say("restore-state", "");
  const file = picker.files[0];
  picker.value = ""; // the same file can be chosen again
  if (!file) return;
  const checked = document.getElementById("backup-checked");
  const show = (lines, isBad = false) => {
    checked.replaceChildren(...lines.map((text) => Object.assign(document.createElement("p"), { textContent: text })));
    checked.classList.toggle("text-highlight", isBad);
    checked.hidden = false;
  };
  if (file.size > +picker.dataset.most) {
    show([`${file.name} is ${size(file.size)}, more than a backup may be.`], true);
    return;
  }
  show([`Checking ${file.name}…`]);
  let reply;
  try {
    reply = await upload(at("/api/maintenance/check"), file);
  } catch {
    reply = null;
  }
  if (!reply) return show(["The file could not be sent. Please try again."], true);
  if (reply.status === 413) return show(["This file is too large to be a backup."], true);
  const answer = await reply.json().catch(() => ({}));
  if (!reply.ok) return show([answer.error ?? "Suwayomi did not answer. Please try again."], true);
  const lines = [`${file.name} is a backup Suwayomi can read.`];
  if (answer.missing_sources.length) lines.push(`Sources it uses that are not installed: ${answer.missing_sources.join(", ")}. Their titles come back, but get no new chapters until the source is installed.`);
  if (answer.missing_trackers.length) lines.push(`Trackers it uses that are not signed in: ${answer.missing_trackers.join(", ")}.`);
  show(lines);
  chosenFile = file;
  restoreStart.hidden = false;
});

const RESTORE_STEPS = {
  IDLE: "Waiting to start",
  RESTORING_CATEGORIES: "Restoring categories",
  RESTORING_MANGA: "Restoring titles",
  RESTORING_META: "Restoring the data of apps",
  RESTORING_SETTINGS: "Restoring settings",
};
const follow = async (id) => {
  for (;;) {
    await new Promise((resolve) => setTimeout(resolve, 1000));
    const reply = await fetch(at(`/api/maintenance/restore/${encodeURIComponent(id)}`), { cache: "no-store" }).catch(() => null);
    if (!reply?.ok) continue; // Suwayomi can be slow while it restores
    const status = await reply.json();
    if (status.state === "SUCCESS") return say("restore-state", "The backup is restored.");
    if (status.state === "FAILURE") return say("restore-state", "Restoring failed partway. What was restored so far stays.", true);
    const count = status.state === "RESTORING_MANGA" && status.totalManga ? `: ${status.mangaProgress} of ${status.totalManga}` : "";
    say("restore-state", `${RESTORE_STEPS[status.state] ?? "Restoring"}${count}…`);
  }
};

document.getElementById("restore-confirm")?.addEventListener("click", async (e) => {
  e.currentTarget.closest("dialog").close();
  if (!chosenFile) return;
  const file = chosenFile;
  chosenFile = null;
  restoreStart.hidden = true;
  say("restore-state", "Sending the backup…");
  const reply = await upload(at("/api/maintenance/restore"), file).catch(() => null);
  const answer = await reply?.json().catch(() => ({}));
  if (!reply?.ok) return say("restore-state", answer?.error ?? "Restoring could not start. Please try again.", true);
  markChanged();
  await follow(answer.id);
});

/* ---- clearing, after saying what is lost ---- */
actions.clear = async (button) => {
  if (!(await sure(button.dataset.confirm, button.dataset.yes))) return;
  await send(at("/api/maintenance/clear"), { what: button.dataset.clear });
  say("clear-state", button.dataset.clear === "images" ? "Cached images are cleared." : "Cookies and cache of the built-in browser are cleared.");
};

/* ---- the version ---- */
actions.checkVersion = async () => {
  say("version-state", "Looking…");
  const reply = await fetch(at("/api/maintenance/version"), { cache: "no-store" }).catch(() => null);
  if (!reply?.ok) return say("version-state", "Could not look for a newer version. Suwayomi may have no connection to the internet.", true);
  const { newer } = await reply.json();
  const line = document.getElementById("version-state");
  if (!newer) return say("version-state", "This is the newest version.");
  say("version-state", `A newer version is out: ${newer.tag}. `);
  if (/^https:\/\//.test(newer.url)) {
    const link = Object.assign(document.createElement("a"), { href: newer.url, target: "_blank", rel: "noopener noreferrer", textContent: "What is new", className: "underline hover:text-fg" });
    line.append(link);
  }
};

/* ---- covers ---- */
actions.coversAll = async (button) => {
  if (!(await sure(button.dataset.confirm, button.dataset.yes))) return;
  await send(at("/api/covers"), {});
  document.getElementById("covers-space").textContent = "Covers are made again as you browse.";
  return "keep";
};
