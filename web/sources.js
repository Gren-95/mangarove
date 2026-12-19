"use strict";
// Updating sources, on Browse and on the page of a chapter that does not open.
/* ---- updating sources ---- */
// Browse polls the panel while updates run; the failure page of a chapter tries again afterwards.
async function pollExtensions(thenReload) {
  for (;;) {
    await new Promise((resolve) => setTimeout(resolve, 1500));
    try {
      const reply = await fetch(at("/browse/extensions"));
      if (!reply.ok) continue;
      const html = await reply.text();
      const panel = document.getElementById("extensions");
      if (panel) panel.innerHTML = html;
      if (!html.includes("data-busy")) return thenReload ? location.reload() : undefined;
    } catch { /* the next round tries again */ }
  }
}
document.addEventListener("click", async (e) => {
  const button = e.target.closest("[data-extensions]");
  if (!button) return;
  button.disabled = true;
  const op = button.dataset.extensions;
  try {
    await send(at("/api/extensions"), op === "look" ? { op } : { op, ids: button.dataset.pkg ? [button.dataset.pkg] : null });
    if (op === "look") {
      const reply = await fetch(at("/browse/extensions"));
      if (reply.ok) document.getElementById("extensions").innerHTML = await reply.text();
    } else {
      if ("thenReload" in button.dataset) button.textContent = "Updating…";
      pollExtensions("thenReload" in button.dataset);
    }
  } catch {
    button.disabled = false;
    notice("That did not work. Please try again.");
  }
});
if (document.querySelector("#extensions [data-busy]")) pollExtensions(false);
