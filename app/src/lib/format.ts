// Small text helpers for the list and the detail.

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** A `YYYY-MM-DD` day (UTC) as "Today", "Yesterday" or "Oct 28". */
export function shortDay(day: string | null | undefined, today = new Date()): string {
  if (!day) return "";
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(day);
  if (!m) return day;
  const [y, mo, d] = [Number(m[1]), Number(m[2]), Number(m[3])];
  const t = Date.UTC(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate());
  const days = Math.round((t - Date.UTC(y, mo - 1, d)) / 86_400_000);
  if (days === 0) return "Today";
  if (days === 1) return "Yesterday";
  const label = `${MONTHS[mo - 1]} ${d}`;
  return y === today.getUTCFullYear() ? label : `${label}, ${y}`;
}

export function usedTimes(n: number): string {
  if (n === 0) return "not used yet";
  if (n === 1) return "used once";
  return `used ${n} times`;
}

/** The kinds in sidebar order, with their names. */
export const KINDS = [
  { kind: "template", label: "Templates", icon: "braces" },
  { kind: "snippet", label: "Snippets", icon: "text" },
  { kind: "context", label: "Context", icon: "person" },
  { kind: "persona", label: "Personas", icon: "person" },
  { kind: "workflow", label: "Workflows", icon: "braces" },
] as const;

/** A library name for people: "acme-eng" → "Acme eng". */
export function libraryLabel(name: string): string {
  const words = name.replace(/-/g, " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** A proposal's state for a chip and a line of text. */
export function proposalLabel(p: { status: string; number?: number | null; unsent: boolean }): {
  chip: string;
  tone?: "warn" | "ok" | "blue";
  text: string;
} {
  const n = p.number ? `#${p.number}` : "Sent";
  const more = p.unsent ? " · new edits not sent" : "";
  switch (p.status) {
    case "not-sent":
      return { chip: "Not sent", text: "Only on this computer" };
    case "changes-requested":
      return { chip: n, tone: "warn", text: `Changes requested${more}` };
    case "not-merged":
      return { chip: n, tone: "warn", text: "Closed without a merge" };
    case "gone":
      return { chip: "Gone", tone: "warn", text: "Closed or merged with edits: check on the host" };
    default:
      return { chip: n, tone: "blue", text: `Waiting for review${more}` };
  }
}

/** Unix seconds as "just now", "5 minutes ago", "3 hours ago" or "2 days ago". */
export function ago(seconds: number, now = Date.now() / 1000): string {
  const s = Math.max(0, now - seconds);
  const unit = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"} ago`;
  if (s < 60) return "just now";
  if (s < 3600) return unit(Math.floor(s / 60), "minute");
  if (s < 86_400) return unit(Math.floor(s / 3600), "hour");
  return unit(Math.floor(s / 86_400), "day");
}
