"use strict";
// The setup walkthrough (src/pages/setup.rs): one step at a time, and it cannot be put away.
const setup = document.getElementById("setup");
if (setup) {
  const form = document.getElementById("setup-form");
  const steps = [...setup.querySelectorAll("[data-step]")];
  const [back, next, finish] = ["setup-back", "setup-next", "setup-finish"].map((id) => document.getElementById(id));
  let current = 0;
  const show = () => {
    steps.forEach((step, i) => { step.hidden = i !== current; });
    back.hidden = current === 0;
    next.hidden = current === steps.length - 1;
    finish.hidden = current !== steps.length - 1;
    steps[current].querySelector("h2").focus();
  };
  setup.addEventListener("cancel", (e) => e.preventDefault());
  setup.addEventListener("close", () => { if (!setup.dataset.done) setup.showModal(); });
  back.addEventListener("click", () => { current--; show(); });
  next.addEventListener("click", () => { current++; show(); });
  // The page comes again in the language chosen, still at the first step.
  document.getElementById("setup-lang")?.addEventListener("change", (e) => { saveSetting("lang", e.target.value); location.reload(); });
  for (const box of form.querySelectorAll("[name=theme]")) box.addEventListener("change", () => saveSetting("theme", box.value));
  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    const chosen = new FormData(form);
    finish.disabled = true;
    try {
      await send(at("/api/setup"), { favourites: !!chosen.get("favourites"), anilist: !!chosen.get("anilist"), mangaupdates: !!chosen.get("mangaupdates") });
      setup.dataset.done = "1";
      location.reload();
    } catch {
      finish.disabled = false;
      await notice(tx("js-common-failed"));
    }
  });
  setup.showModal();
  show();
}
