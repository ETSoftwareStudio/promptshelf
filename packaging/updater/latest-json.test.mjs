import assert from "node:assert/strict";
import { test } from "node:test";
import { manifest, platforms } from "./latest-json.mjs";

const tag = "v1.2.3";
const date = new Date("2026-12-01T10:00:00Z");
const all = platforms(tag).flatMap(({ file }) => [file, `${file}.sig`]);
const read = (f) => `sig of ${f.replace(/\.sig$/, "")}\n`;

test("every installer with a signature gets its keys", () => {
  const m = manifest(tag, all, read, "Notes", date);
  assert.equal(m.version, "1.2.3");
  assert.equal(m.notes, "Notes");
  assert.equal(m.pub_date, "2026-12-01T10:00:00.000Z");
  assert.deepEqual(Object.keys(m.platforms).sort(), [
    "darwin-aarch64",
    "darwin-aarch64-app",
    "darwin-x86_64",
    "darwin-x86_64-app",
    "linux-x86_64-appimage",
    "linux-x86_64-deb",
    "windows-x86_64",
    "windows-x86_64-msi",
    "windows-x86_64-nsis",
  ]);
  const mac = m.platforms["darwin-aarch64"];
  assert.equal(mac.signature, "sig of PromptShelf-v1.2.3-macos-universal.app.tar.gz");
  assert.equal(
    mac.url,
    "https://github.com/ETSoftwareStudio/promptshelf/releases/download/v1.2.3/PromptShelf-v1.2.3-macos-universal.app.tar.gz",
  );
  assert.equal(m.platforms["windows-x86_64"].url, m.platforms["windows-x86_64-nsis"].url);
});

test("a .deb install never gets the AppImage", () => {
  const m = manifest(tag, all, read, "", date);
  assert.equal(m.platforms["linux-x86_64"], undefined);
  assert.match(m.platforms["linux-x86_64-deb"].url, /\.deb$/);
  assert.match(m.platforms["linux-x86_64-appimage"].url, /\.AppImage$/);
});

test("an installer without its .sig is left out", () => {
  const files = all.filter((f) => !f.endsWith(".msi.sig") && !f.includes("macos"));
  const m = manifest(tag, files, read, "", date);
  assert.equal(m.platforms["windows-x86_64-msi"], undefined);
  assert.equal(m.platforms["darwin-aarch64"], undefined);
  assert.ok(m.platforms["windows-x86_64-nsis"]);
});
