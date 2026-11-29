// A dossier list's address (docs/adr/9000 §5): the list, the search, "assigned to me", the page; and what it asks the
// server for. Apart from the list's components, so a route reads its search without loading the table
// (docs/adr/9005: the route's search and loader stay in the first bundle, its page comes when opened).
import { z } from 'zod';
import type { ListAsk } from '@/api/portal';
import type { DossierDirection } from '@/api/types';

/** The statuses a list calls open and closed (a draft is open on the professional's side only). */
export const OPEN = ['submitted', 'in_review', 'changes_requested', 'sent', 'accepted', 'delivered', 'revision_requested'];
export const CLOSED = ['approved', 'rejected', 'withdrawn', 'completed', 'declined', 'cancelled'];

export const listSearch = z.object({
  liste: z.enum(['sira', 'acik', 'kapanan', 'tumu', 'arsiv']).optional().catch(undefined),
  ara: z.string().optional().catch(undefined),
  // `bana=1` in the links people kept.
  // `.optional()` after the transform keeps the key optional in the parsed type, as the router's own search is.
  bana: z
    .union([z.boolean(), z.number(), z.string()])
    .transform((v) => (v === true || v === 1 || v === '1' ? true : undefined))
    .optional()
    .catch(undefined),
  sayfa: z.number().int().min(1).optional().catch(undefined),
  boyut: z.number().int().min(10).max(100).optional().catch(undefined),
});

export type ListSearch = z.infer<typeof listSearch>;
export type ListKey = NonNullable<ListSearch['liste']>;

/** What a list asks the server for. The professional's side (theirs, an office's) sees its drafts among the open. */
export function askOf(direction: DossierDirection, s: ListSearch, fallback: ListKey, drafts = false): ListAsk {
  const list = s.liste ?? fallback;
  const size = s.boyut ?? 25;
  const open = drafts ? ['draft', ...OPEN] : OPEN;
  return {
    direction,
    status: list === 'acik' ? open.join(',') : list === 'kapanan' ? CLOSED.join(',') : undefined,
    q: s.ara?.trim() || undefined,
    mine: s.bana || undefined,
    awaiting: list === 'sira' || undefined,
    archived: list === 'arsiv' || undefined,
    limit: size,
    offset: ((s.sayfa ?? 1) - 1) * size,
  };
}
