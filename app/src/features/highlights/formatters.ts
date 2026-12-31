import type { HighlightGroup, HighlightItem } from "./types";

export function formatHighlightMarkdown(h: HighlightItem): string {
  const quote = h.text
    .trim()
    .split("\n")
    .map((line) => `> ${line}`)
    .join("\n");
  return h.annotation ? `${quote}\n\n**Note:** ${h.annotation.trim()}` : quote;
}

export function formatBookHighlightsMarkdown(group: HighlightGroup): string {
  return [
    `# ${group.title}\n*${group.author}*\n`,
    ...group.items.map(formatHighlightMarkdown),
  ].join("\n\n---\n\n");
}

export function filterHighlights(items: HighlightItem[], query: string): HighlightItem[] {
  const q = query.trim().toLowerCase();
  if (!q) return items;
  return items.filter((h) =>
    `${h.bookTitle} ${h.author} ${h.text} ${h.annotation ?? ""}`.toLowerCase().includes(q),
  );
}

export function groupHighlightsByBook(items: HighlightItem[]): HighlightGroup[] {
  const map = new Map<string, HighlightGroup>();
  for (const h of items) {
    const key = `${h.bookTitle}|||${h.author}`;
    const existing = map.get(key);
    if (existing) {
      existing.items.push(h);
    } else {
      map.set(key, { title: h.bookTitle, author: h.author, items: [h] });
    }
  }
  return Array.from(map.values()).sort((a, b) => a.title.localeCompare(b.title));
}
