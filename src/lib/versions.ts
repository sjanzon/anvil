/** Compares version numbers numerically: 8.10 > 8.9 (for Array.sort) */
export function catalogKey(a: string, b: string): number {
  const pa = a.split(/\D+/).filter(Boolean).map(Number);
  const pb = b.split(/\D+/).filter(Boolean).map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const diff = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

import type { Product } from "./api";

/** Products whose branch is the major version alone: PostgreSQL 18.7 → 18, Node.js 24.11.1 → 24 */
const MAJOR_BRANCHES: Product[] = ["postgresql", "node"];

/** Version branch from the first two numbers, e.g. "8.3" for 8.3.14 */
export function branchOf(version: string, product?: Product): string {
  const count = product && MAJOR_BRANCHES.includes(product) ? 1 : 2;
  return version.split(/\D+/).filter(Boolean).slice(0, count).join(".");
}
