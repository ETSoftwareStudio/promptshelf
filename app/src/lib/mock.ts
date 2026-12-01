// A pretend shelf for `vp dev` in a plain browser, so the UI can be built and
// looked at without Tauri. Only dev builds load it. Every name is made up.

import { isCommand } from "./filler.svelte";
import { readFields } from "./promptdoc";
import { PINS, PROMPTS, RESOLVED, type MockPrompt } from "./mock-data";
import { callAbout } from "./mock-about";
import { callMore } from "./mock-more";
import { state, sync } from "./mock-state";
import type {
  Detail,
  FillView,
  Kind,
  Link,
  Overview,
  Piece,
  Query,
  SendResult,
  SettingsView,
  Summary,
  SyncReport,
  Value,
} from "./types";

let pins = [...PINS];

/** Links that `#link-<name>` in the URL hash sends at start-up. */
const LINKS: Record<string, Link> = {
  open: { route: "open", library: "personal", id: "strict-pr-review" },
  fill: { route: "fill", library: "personal", id: "strict-pr-review" },
  search: { route: "search", query: "release" },
  new: { route: "new", title: "Standup notes" },
  missing: { route: "open", library: "personal", id: "no-such-prompt" },
  bad: { route: "bad", reason: '"import" links are not supported yet' },
};

let pendingLink: Link | null =
  typeof location === "undefined"
    ? null
    : (LINKS[/#link-(\w+)/.exec(location.hash)?.[1] ?? ""] ?? null);

/** Sends a link to the library window, as the Tauri side does when the
 *  system opens a `promptshelf://` link. In the browser console:
 *  `mockLink({ route: "fill", library: "personal", id: "strict-pr-review" })`. */
export function mockLink(link: Link): void {
  pendingLink = link;
  window.dispatchEvent(new CustomEvent("mock:link"));
}

if (typeof window !== "undefined") Object.assign(window, { mockLink });

const fullId = (p: MockPrompt) => `${p.library}/${p.id}`;
const find = (id: string) => PROMPTS.find((p) => fullId(p) === id || p.id === id);

function summary(p: MockPrompt): Summary {
  const pos = pins.indexOf(fullId(p));
  return {
    fullId: fullId(p),
    id: p.id,
    library: p.library,
    kind: p.kind,
    title: p.title,
    description: p.description,
    tags: p.tags,
    pin: pos >= 0 ? pos + 1 : null,
    uses: p.uses,
    lastUsed: p.lastUsed,
    proposal: state.proposals.some((x) => x.fullId === fullId(p)),
  };
}

function file(p: MockPrompt): string {
  const lines = ["---", `id: ${p.id}`, `title: ${p.title}`, `kind: ${p.kind}`];
  if (p.description) lines.push(`description: ${p.description}`);
  if (p.tags.length) lines.push(`tags: [${p.tags.join(", ")}]`);
  const vars = Object.entries(p.vars);
  if (vars.length) {
    lines.push("vars:");
    for (const [name, spec] of vars) lines.push(`  ${name}: ${JSON.stringify(spec)}`);
  }
  lines.push("---");
  return `${lines.join("\n")}\n${p.body}`;
}

function render(p: MockPrompt, values: Record<string, Value>): FillView {
  const pieces: Piece[] = [];
  const re = /\{\{\s*([A-Za-z_][\w-]*)\s*\}\}/g;
  let last = 0;
  for (let m = re.exec(p.body); m; m = re.exec(p.body)) {
    if (m.index > last) pieces.push({ type: "text", text: p.body.slice(last, m.index) });
    const v = values[m[1]];
    pieces.push(v?.value ? { type: "value", name: m[1], ...v } : { type: "open", name: m[1] });
    last = m.index + m[0].length;
  }
  if (last < p.body.length) pieces.push({ type: "text", text: p.body.slice(last) });
  const text = pieces
    .map((x) => (x.type === "text" ? x.text : x.type === "value" ? x.value : `{{${x.name}}}`))
    .join("");
  const names = Object.keys(p.vars);
  const missing = names.filter((n) => !values[n]?.value).map((name) => ({ name, ...p.vars[name] }));
  const complete = missing.length === 0;
  return {
    fullId: fullId(p),
    pieces,
    text,
    sendText: complete
      ? text
      : `${text.trimEnd()}\n\nSome blanks in this prompt are not filled. Fill each blank from the conversation so far.\n`,
    complete,
    values: names.filter((n) => values[n]?.value).map((name) => ({ name, ...values[name] })),
    missing,
    specs: p.vars,
  };
}

function list(q: Query): Summary[] {
  let all = PROMPTS.filter(
    (p) => (!q.library || p.library === q.library) && (!q.kind || p.kind === q.kind),
  );
  const words = q.text.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length) {
    all = all.filter((p) =>
      words.every((w) =>
        `${p.id} ${p.title} ${p.tags.join(" ")} ${p.body}`.toLowerCase().includes(w),
      ),
    );
    return all.map(summary);
  }
  if (q.view === "recent") {
    return all
      .filter((p) => p.uses > 0)
      .sort((a, b) => (b.lastUsed ?? "").localeCompare(a.lastUsed ?? ""))
      .map(summary);
  }
  const s = all.map(summary);
  return [
    ...s.filter((x) => x.pin).sort((a, b) => (a.pin ?? 0) - (b.pin ?? 0)),
    ...s.filter((x) => !x.pin),
  ];
}

function overview(): Overview {
  const kinds = new Map<Kind, number>();
  const shown = PROMPTS.filter((p) => state.libraries.some((l) => l.name === p.library));
  for (const p of shown) kinds.set(p.kind, (kinds.get(p.kind) ?? 0) + 1);
  return {
    configPath: "~/.config/promptshelf/config.toml",
    hasConfig: state.configured,
    personal: "personal",
    libraries: state.libraries.map((l) => ({
      ...l,
      count: shown.filter((p) => p.library === l.name).length,
      lastSync: state.lastSync[l.name] ?? null,
    })),
    kinds: [...kinds].map(([kind, count]) => ({ kind, count })),
    total: shown.length,
    pins: pins.map((id, i) => ({
      fullId: id,
      title: find(id)?.title ?? id,
      position: i + 1,
      exists: Boolean(find(id)),
    })),
    diagnostics: location.hash.includes("problems")
      ? [
          {
            path: "~/Prompts/personal/templates/broken.md",
            message: "did not find expected node content at line 2 column 7",
            library: "personal",
            file: "templates/broken.md",
            help: "The block between the --- lines is not valid YAML. Edit the file to fix it.",
          },
        ]
      : [],
    updates: state.updates.length,
    proposals: state.proposals.length,
    syncProblems: Object.entries(state.lastSync)
      .filter(([, x]) => x.error || x.conflicts.length)
      .map(([name]) => name),
  };
}

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Commands of the mock that return nothing. */
const NO_RESULT = new Set([
  "update_library",
  "withdraw_proposal",
  "dismiss_update",
  "delete_prompt",
  "save_file",
  "open_url",
  "link_handled",
  "sidebar_shown",
]);

let settings = {
  hotkey: "CommandOrControl+Shift+Space",
  workDir: "~/code/payments",
  checkUpdates: true,
};

export async function call(cmd: string, a: Record<string, unknown>): Promise<unknown> {
  const id = a.id as string;
  const p = id ? find(id) : undefined;
  const about = callAbout(cmd, a);
  if (about !== undefined) return about;
  const more = await callMore(cmd, a);
  if (more !== undefined || NO_RESULT.has(cmd)) return more;
  if (id && !p && cmd !== "unpin_prompt") throw new Error(`no prompt with the ID "${id}"`);
  switch (cmd) {
    case "overview":
      return overview();
    case "reload":
      return undefined;
    case "list_prompts":
      return list(a.query as Query);
    case "get_prompt":
      return {
        ...summary(p!),
        path: `~/Prompts/${p!.library}/templates/${p!.id}.md`,
        body: p!.body,
        vars: p!.vars,
        file: file(p!),
        writes: state.libraries.find((l) => l.name === p!.library)?.writes ?? "commit",
        proposalInfo: state.proposals.find((x) => x.fullId === fullId(p!)) ?? null,
        blocked: state.updates
          .filter((u) => u.fullId === fullId(p!))
          .flatMap((u) => (u.new_commands ?? []).filter((c) => !u.allowed.includes(c))),
      } satisfies Detail;
    case "fill_prompt": {
      await wait(250);
      const given = a.given as Record<string, string>;
      const values: Record<string, Value> = {};
      for (const [name, spec] of Object.entries(p!.vars)) {
        if (given[name]) values[name] = { value: given[name], source: "given" };
        else if (RESOLVED[name] && spec.from && (a.run !== false || !isCommand(spec.from)))
          values[name] = RESOLVED[name];
        else if (spec.default) values[name] = { value: spec.default, source: "default" };
      }
      const view = render(p!, values);
      if (p!.id === "release-notes")
        view.missing = view.missing.map((m) =>
          m.name === "version" ? { ...m, reason: "no tag yet; type the version" } : m,
        );
      return view;
    }
    case "render_prompt":
      return render(p!, a.values as Record<string, Value>);
    case "send_prompt": {
      const view = render(p!, a.values as Record<string, Value>);
      p!.uses += 1;
      return {
        text: view.sendText,
        copied: true,
        pasted: Boolean(a.paste),
        message: null,
      } satisfies SendResult;
    }
    case "pin_prompt":
      pins = [...pins.filter((x) => x !== fullId(p!)), fullId(p!)];
      return pins;
    case "unpin_prompt":
      pins = pins.filter((x) => x !== id && x !== (p ? fullId(p) : ""));
      return pins;
    case "save_prompt_file": {
      const f = readFields(a.text as string);
      Object.assign(p!, { body: f.body, vars: f.vars, tags: f.tags, title: f.title || p!.title });
      return fullId(p!);
    }
    case "create_prompt": {
      await wait(150);
      const title = (a.title as string).trim() || "Untitled";
      const library = (a.library as string | null) ?? "personal";
      const base =
        title
          .toLowerCase()
          .replace(/[^a-z0-9]+/g, "-")
          .replace(/^-|-$/g, "") || "untitled";
      let id = base;
      for (let n = 2; PROMPTS.some((x) => x.library === library && x.id === id); n++)
        id = `${base}-${n}`;
      const body = a.body as string;
      const np: MockPrompt = {
        library,
        id,
        kind: (a.kind as Kind) ?? "template",
        title,
        tags: [],
        vars: {},
        body: body.endsWith("\n") ? body : `${body}\n`,
        uses: 0,
      };
      PROMPTS.push(np);
      return fullId(np);
    }
    case "sync_libraries":
      await wait(600);
      return sync(a.library as string | null) satisfies SyncReport[];
    case "get_settings":
    case "set_settings":
      if (cmd === "set_settings") settings = a.settings as typeof settings;
      return {
        settings,
        hotkeyError: null,
        pasteNote: null,
        configPath: "~/.config/promptshelf/config.toml",
        settingsPath: "~/.config/promptshelf/desktop.toml",
      } satisfies SettingsView;
    case "open_window":
    case "hide_panel":
      return undefined;
    case "take_link": {
      const link = pendingLink;
      pendingLink = null;
      return link;
    }
    case "copy_link":
      return { link: `promptshelf://open/${fullId(p!)}`, copied: true };
  }
  throw new Error(`mock: no command ${cmd}`);
}
