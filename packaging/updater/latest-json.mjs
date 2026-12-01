// Writes latest.json, the file the desktop app's updater reads, from the
// installers and their .sig files in a folder. Each platform key points to an
// installer of the same kind as the one the app came from: an app installed
// from the .deb gets the next .deb, never the AppImage.
// Usage: node packaging/updater/latest-json.mjs <tag> <folder> [notes] > latest.json
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = "ETSoftwareStudio/promptshelf";

/** The installer names the release workflow gives, and their updater keys. */
export function platforms(tag) {
  const p = `PromptShelf-${tag}`;
  return [
    // One universal app for both Mac architectures.
    { file: `${p}-macos-universal.app.tar.gz`, keys: ["darwin-aarch64", "darwin-x86_64", "darwin-aarch64-app", "darwin-x86_64-app"] },
    { file: `${p}-windows-x64-setup.exe`, keys: ["windows-x86_64", "windows-x86_64-nsis"] },
    { file: `${p}-windows-x64.msi`, keys: ["windows-x86_64-msi"] },
    // No plain linux-x86_64 key: the AppImage and the .deb install differently.
    { file: `${p}-linux-x86_64.AppImage`, keys: ["linux-x86_64-appimage"] },
    { file: `${p}-linux-amd64.deb`, keys: ["linux-x86_64-deb"] },
  ];
}

/**
 * Builds the manifest. `files` lists the names in the folder and `read`
 * returns a file's text. An installer without its .sig is left out.
 */
export function manifest(tag, files, read, notes = "", date = new Date()) {
  const out = {
    version: tag.replace(/^v/, ""),
    notes,
    pub_date: date.toISOString(),
    platforms: {},
  };
  for (const { file, keys } of platforms(tag)) {
    if (!files.includes(file) || !files.includes(`${file}.sig`)) continue;
    const entry = {
      signature: read(`${file}.sig`).trim(),
      url: `https://github.com/${REPO}/releases/download/${tag}/${file}`,
    };
    for (const key of keys) out.platforms[key] = entry;
  }
  return out;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [tag, dir, notes = ""] = process.argv.slice(2);
  if (!tag || !dir) {
    console.error("usage: latest-json.mjs <tag> <folder> [notes]");
    process.exit(2);
  }
  const files = readdirSync(dir);
  const out = manifest(tag, files, (f) => readFileSync(join(dir, f), "utf8"), notes);
  if (Object.keys(out.platforms).length === 0) {
    console.error(`no signed installer for ${tag} in ${dir}`);
    process.exit(1);
  }
  process.stdout.write(`${JSON.stringify(out, null, 2)}\n`);
}
