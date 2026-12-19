"use strict";
// Finding, adding and managing sources: installing, choosing languages, switching on and off,
// removing, the settings of a source, and repositories.
// Like send() in app.js, but a refusal carries the server's reason, which is shown as it is.
const ask = async (url, body) => {
  const reply = await fetch(url, { method: "POST", headers: { "content-type": "application/json", "x-mangarove": "1" }, body: JSON.stringify(body) });
  const text = await reply.text();
  if (!reply.ok) throw new Error(text || tx("js-browse-failed"));
  markChanged();
  return text;
};
const say = (box, text) => { box.textContent = text; box.hidden = !text; };

/* ---- the list to add from ---- */
const finder = document.getElementById("find-sources");
if (finder) finder.addEventListener("change", (e) => { if (e.target.matches("select")) finder.requestSubmit(); });

document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-ext-install]");
  if (!button) return;
  const row = button.closest("li");
  const result = row.querySelector(".ext-result");
  const label = button.querySelector("span");
  button.disabled = true;
  button.setAttribute("aria-busy", "true");
  label.textContent = tx("js-browse-installing");
  say(result, "");
  try {
    result.innerHTML = await ask(at("/api/sources/install"), { pkg: button.dataset.extInstall });
    result.hidden = false;
    row.querySelector(".ext-action").replaceChildren(Object.assign(document.createElement("span"), { className: "text-sm text-muted", textContent: tx("js-browse-installed") }));
    result.querySelector("input, a")?.focus();
  } catch (error) {
    const reason = Object.assign(document.createElement("p"), { className: "text-sm text-highlight", textContent: error.message });
    reason.setAttribute("role", "alert");
    result.replaceChildren(reason);
    result.hidden = false;
    button.disabled = false;
    button.removeAttribute("aria-busy");
    label.textContent = tx("js-browse-try-again");
  }
});

// After installing one with sources in many languages: which to switch on.
document.addEventListener("submit", async (e) => {
  const form = e.target.closest("form[data-languages]");
  if (!form) return;
  e.preventDefault();
  const on = [...form.querySelectorAll("input[name=source]:checked")].map((input) => input.value);
  const error = form.querySelector("[role=alert]");
  if (!on.length) return say(error, tx("js-browse-choose-language"));
  const button = form.querySelector("button");
  button.disabled = true;
  try {
    form.outerHTML = await ask(at("/api/sources/languages"), { pkg: form.dataset.languages, on });
  } catch (failure) {
    say(error, failure.message);
    button.disabled = false;
  }
});

/* ---- installed ---- */
document.addEventListener("change", async ({ target }) => {
  if (!target.matches("input[data-source-enable]")) return;
  target.disabled = true;
  try {
    await ask(at("/api/sources/enable"), { source: target.dataset.sourceEnable, on: target.checked });
  } catch (error) {
    target.checked = !target.checked;
    notice(error.message);
  }
  target.disabled = false;
});

// Removing one that titles use asks first, and offers to move them.
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-ext-remove], [data-ext-remove-anyway], [data-remove-cancel]");
  if (!button) return;
  const item = button.closest("[data-pkg]");
  const warning = item.querySelector("[data-remove-warning]");
  if ("removeCancel" in button.dataset) {
    warning.hidden = true;
    return;
  }
  const force = "extRemoveAnyway" in button.dataset;
  if (!force && +button.dataset.titles > 0) {
    warning.hidden = false;
    warning.querySelector("a").focus();
    return;
  }
  if (!force && !(await sure(tx("js-browse-remove-extension", { name: button.dataset.name }), tx("js-browse-remove")))) return;
  button.disabled = true;
  try {
    await ask(at("/api/sources/remove"), { pkg: item.dataset.pkg, force });
    location.reload();
  } catch (error) {
    button.disabled = false;
    notice(error.message);
  }
});

/* ---- the settings of a source: each change is saved at once ---- */
const settingsForm = document.getElementById("source-settings");
if (settingsForm) {
  const state = document.getElementById("settings-state");
  settingsForm.addEventListener("submit", (e) => e.preventDefault());
  settingsForm.addEventListener("change", async ({ target }) => {
    const field = target.closest("[data-position]");
    if (!field) return;
    const kind = field.dataset.kind;
    const value = kind === "switch" || kind === "checkbox" ? target.checked
      : kind === "multi" ? [...field.querySelectorAll("input:checked")].map((input) => input.value)
      : target.value;
    state.textContent = tx("js-browse-saving");
    try {
      await ask(at("/api/sources/preference"), { source: settingsForm.dataset.source, position: +field.dataset.position, kind, value });
      state.textContent = tx("js-browse-saved");
    } catch (error) {
      state.textContent = error.message;
    }
  });
}

/* ---- repositories ---- */
const repoForm = document.getElementById("repo-add");
if (repoForm) {
  const error = document.getElementById("repo-error");
  repoForm.addEventListener("submit", async (e) => {
    e.preventDefault();
    const button = repoForm.querySelector("button");
    const label = button.querySelector("span");
    button.disabled = true;
    label.textContent = tx("js-browse-adding");
    say(error, "");
    try {
      await ask(at("/api/sources/repos"), { op: "add", url: repoForm.elements.url.value });
      location.reload();
    } catch (failure) {
      say(error, failure.message);
      button.disabled = false;
      label.textContent = tx("js-browse-add");
    }
  });
}
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-repo-remove]");
  if (!button) return;
  const installed = +button.dataset.installed;
  const question = installed ? tx("js-browse-remove-repo-used", { count: installed }) : tx("js-browse-remove-repo");
  if (!(await sure(question, tx("js-browse-remove")))) return;
  button.disabled = true;
  try {
    await ask(at("/api/sources/repos"), { op: "remove", url: button.dataset.repoRemove });
    location.reload();
  } catch (error) {
    button.disabled = false;
    notice(error.message);
  }
});
