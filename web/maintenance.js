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
  say("backup-state", tx("js-maintenance-backup-making"));
  let reply;
  try {
    reply = await fetch(at("/api/maintenance/backup"), { method: "POST", cache: "no-store", headers: { ...OWN, "content-type": "application/json" }, body: JSON.stringify(flags) });
  } catch {
    reply = null;
  }
  if (!reply?.ok) {
    say("backup-state", tx("js-maintenance-backup-failed"), true);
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
  say("backup-state", tx("js-maintenance-backup-made", { name, size: size(file.size) }));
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
    show([tx("js-maintenance-file-too-big", { name: file.name, size: size(file.size) })], true);
    return;
  }
  show([tx("js-maintenance-checking", { name: file.name })]);
  let reply;
  try {
    reply = await upload(at("/api/maintenance/check"), file);
  } catch {
    reply = null;
  }
  if (!reply) return show([tx("js-maintenance-not-sent")], true);
  if (reply.status === 413) return show([tx("js-maintenance-too-large")], true);
  const answer = await reply.json().catch(() => ({}));
  if (!reply.ok) return show([answer.error ?? tx("js-maintenance-no-answer")], true);
  const lines = [tx("js-maintenance-readable", { name: file.name })];
  if (answer.missing_sources.length) lines.push(tx("js-maintenance-missing-sources", { list: answer.missing_sources.join(", ") }));
  if (answer.missing_trackers.length) lines.push(tx("js-maintenance-missing-trackers", { list: answer.missing_trackers.join(", ") }));
  show(lines);
  chosenFile = file;
  restoreStart.hidden = false;
});

const RESTORE_STEPS = {
  IDLE: tx("js-maintenance-step-idle"),
  RESTORING_CATEGORIES: tx("js-maintenance-step-categories"),
  RESTORING_MANGA: tx("js-maintenance-step-manga"),
  RESTORING_META: tx("js-maintenance-step-meta"),
  RESTORING_SETTINGS: tx("js-maintenance-step-settings"),
};
const follow = async (id) => {
  for (;;) {
    await new Promise((resolve) => setTimeout(resolve, 1000));
    const reply = await fetch(at(`/api/maintenance/restore/${encodeURIComponent(id)}`), { cache: "no-store" }).catch(() => null);
    if (!reply?.ok) continue; // Suwayomi can be slow while it restores
    const status = await reply.json();
    if (status.state === "SUCCESS") return say("restore-state", tx("js-maintenance-restored"));
    if (status.state === "FAILURE") return say("restore-state", tx("js-maintenance-restore-failed"), true);
    const step = RESTORE_STEPS[status.state] ?? tx("js-maintenance-step-other");
    say("restore-state", status.state === "RESTORING_MANGA" && status.totalManga
      ? tx("js-maintenance-step-count", { step, done: status.mangaProgress, total: status.totalManga })
      : tx("js-maintenance-step", { step }));
  }
};

document.getElementById("restore-confirm")?.addEventListener("click", async (e) => {
  e.currentTarget.closest("dialog").close();
  if (!chosenFile) return;
  const file = chosenFile;
  chosenFile = null;
  restoreStart.hidden = true;
  say("restore-state", tx("js-maintenance-sending"));
  const reply = await upload(at("/api/maintenance/restore"), file).catch(() => null);
  const answer = await reply?.json().catch(() => ({}));
  if (!reply?.ok) return say("restore-state", answer?.error ?? tx("js-maintenance-restore-not-started"), true);
  markChanged();
  await follow(answer.id);
});

/* ---- clearing, after saying what is lost ---- */
actions.clear = async (button) => {
  if (!(await sure(button.dataset.confirm, button.dataset.yes))) return;
  await send(at("/api/maintenance/clear"), { what: button.dataset.clear });
  say("clear-state", button.dataset.clear === "images" ? tx("js-maintenance-cleared-images") : tx("js-maintenance-cleared-browser"));
};

/* ---- the version ---- */
actions.checkVersion = async () => {
  say("version-state", tx("js-maintenance-looking"));
  const reply = await fetch(at("/api/maintenance/version"), { cache: "no-store" }).catch(() => null);
  if (!reply?.ok) return say("version-state", tx("js-maintenance-version-failed"), true);
  const { newer } = await reply.json();
  const line = document.getElementById("version-state");
  if (!newer) return say("version-state", tx("js-maintenance-newest"));
  say("version-state", tx("js-maintenance-newer", { tag: newer.tag }));
  if (/^https:\/\//.test(newer.url)) {
    const link = Object.assign(document.createElement("a"), { href: newer.url, target: "_blank", rel: "noopener noreferrer", textContent: tx("js-maintenance-what-is-new"), className: "underline hover:text-fg" });
    line.append(link);
  }
};

/* ---- covers ---- */
actions.coversAll = async (button) => {
  if (!(await sure(button.dataset.confirm, button.dataset.yes))) return;
  await send(at("/api/covers"), {});
  document.getElementById("covers-space").textContent = tx("js-maintenance-covers-again");
  return "keep";
};
