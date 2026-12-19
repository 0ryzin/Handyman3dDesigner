/**
 * One way of sorting products into rooms, categories and subcategories, filtering by retailer and
 * search words, and grouping versions of one product: shared by the Shop and the designer's
 * product list so both show the same products in the same places.
 */
export interface Listed {
  room: string; category: string; subcategory: string; retailer: string;
  name: string; code: string; colour: string; family: string;
}

/** Categories in the order the room's list gives them, then any others, each with its count. */
export function categoriesOf<T extends Listed>(list: T[], order: string[]): [string, number][] {
  const counts = new Map<string, number>();
  for (const p of list) if (p.category) counts.set(p.category, (counts.get(p.category) ?? 0) + 1);
  const known = order.filter((c) => counts.has(c));
  const rest = [...counts.keys()].filter((c) => !order.includes(c)).sort();
  return [...known, ...rest].map((c) => [c, counts.get(c) ?? 0]);
}

/** A category's subcategories with counts (none when the category isn't split). */
export function subcategoriesOf<T extends Listed>(list: T[], category: string | null): [string, number][] {
  if (!category) return [];
  const counts = new Map<string, number>();
  for (const p of list) if (p.category === category && p.subcategory) counts.set(p.subcategory, (counts.get(p.subcategory) ?? 0) + 1);
  return counts.size > 1 ? [...counts.entries()].sort((a, b) => a[0].localeCompare(b[0])) : [];
}

export function retailersOf<T extends Listed>(list: T[]): string[] {
  return Array.from(new Set(list.map((p) => p.retailer).filter(Boolean))).sort();
}

export interface Filter { category: string | null; subcategory: string | null; retailer: string | null; query: string }

export function applyFilter<T extends Listed>(list: T[], f: Filter): T[] {
  const words = f.query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  return list.filter((p) =>
    (!f.category || p.category === f.category)
    && (!f.subcategory || p.subcategory === f.subcategory)
    && (!f.retailer || p.retailer === f.retailer)
    && words.every((w) => `${p.name} ${p.code} ${p.colour} ${p.retailer} ${p.subcategory}`.toLowerCase().includes(w)));
}

/** Versions of one product together, in the list's order (the first version leads its group). */
export function groupVersions<T extends Listed>(list: T[]): T[][] {
  const groups: T[][] = [];
  const byFamily = new Map<string, T[]>();
  for (const p of list) {
    if (!p.family) { groups.push([p]); continue; }
    const g = byFamily.get(p.family);
    if (g) g.push(p);
    else { const n = [p]; byFamily.set(p.family, n); groups.push(n); }
  }
  return groups;
}

/** "checked 18 Dec 2026" from a yyyy-mm-dd date, or "". */
export function checkedText(iso: string): string {
  const d = /^\d{4}-\d{2}-\d{2}/.test(iso) ? new Date(iso.slice(0, 10) + "T12:00:00") : null;
  return d && !isNaN(d.getTime()) ? `checked ${d.toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" })}` : "";
}
