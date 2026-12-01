// The browser mock for Settings → About, the star card and updates. The links
// are the real ones; the version, OS and architecture are made up. `#star` in
// the URL shows the star card, `#update` a downloaded update and
// `#update-failed` a failed check, for the UI walkthrough.

import type { AboutView, AppUpdate } from "./types";

const REPO = "https://github.com/ETSoftwareStudio/promptshelf";

let starred = false;

const update: AppUpdate = {
  current: "0.1.0",
  phase: location.hash.includes("update-failed")
    ? "failed"
    : location.hash.includes("update")
      ? "ready"
      : "latest",
  offer: false,
  auto: true,
  checkedAt: Math.floor(Date.now() / 1000) - 2 * 3600,
};
if (update.phase === "ready")
  Object.assign(update, { version: "0.2.0", notesUrl: `${REPO}/releases/tag/v0.2.0`, offer: true });
if (update.phase === "failed") update.error = "Could not reach GitHub (error sending request).";

function sendUpdate(): AppUpdate {
  const view = { ...update };
  window.dispatchEvent(new CustomEvent("mock:update-status", { detail: view }));
  return view;
}

export function callAbout(cmd: string, a: Record<string, unknown>): unknown {
  switch (cmd) {
    case "star_card":
      return location.hash.includes("star") && !starred;
    case "answer_star":
      starred = true;
      if (a.answer === "star") window.open(REPO, "_blank", "noopener");
      return null;
    case "update_status":
      return { ...update };
    case "check_updates":
      if (update.phase !== "ready") Object.assign(update, { phase: "latest", error: null });
      update.checkedAt = Math.floor(Date.now() / 1000);
      return sendUpdate();
    case "answer_update":
      update.offer = false;
      return sendUpdate();
    case "install_update":
      throw new Error("The browser mock can't install updates.");
    case "about":
      return {
        version: "0.1.0",
        os: "macos",
        arch: "aarch64",
        links: {
          repo: REPO,
          releases: `${REPO}/releases`,
          issue: `${REPO}/issues/new?body=${encodeURIComponent("---\nPromptShelf 0.1.0, macos, aarch64\n")}`,
          licence: `${REPO}/blob/main/LICENSE`,
          site: "https://etsoftware.studio",
        },
      } satisfies AboutView;
  }
  return undefined;
}
