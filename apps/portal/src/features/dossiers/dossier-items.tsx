// A short list of dossiers on an overview: what it is, where, whose turn, how long; each opens its page.
import { Link } from '@tanstack/react-router';
import { ChevronRight, Inbox, Send } from 'lucide-react';
import type { ReactNode } from 'react';
import type { DossierSummary } from '@/api/types';
import { since } from '@/lib/format';
import { ClockBadge, DossierStatus, siteText } from './shared';

export function DossierItems({
  items,
  hrefOf,
  counterpart,
  empty,
}: {
  items: DossierSummary[];
  hrefOf: (d: DossierSummary) => string;
  /** Who is on the other side, as the reader names them. */
  counterpart: (d: DossierSummary) => string;
  empty: ReactNode;
}) {
  if (!items.length) return <>{empty}</>;
  return (
    <ul className="divide-y">
      {items.map((d) => {
        const Icon = d.direction === 'application' ? Inbox : Send;
        const site = siteText(d.site);
        return (
          <li key={d.id}>
            <Link to={hrefOf(d)} className="hover:bg-muted/50 group flex items-center gap-3 px-4 py-3.5 transition-colors sm:px-5">
              <span className="bg-muted text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg">
                <Icon className="size-4" />
              </span>
              <span className="grid min-w-0 flex-1 gap-0.5">
                <span className="min-w-0 truncate text-sm font-medium">{d.title}</span>
                <span className="text-muted-foreground min-w-0 truncate text-xs">
                  <span className="tabular">{d.number ?? 'Taslak'}</span> · {counterpart(d)}
                  {site ? ` · ${site}` : ''}
                </span>
                {/* On a phone the state goes under the line, where there is room for it. */}
                <span className="mt-1 flex flex-wrap items-center gap-2 sm:hidden">
                  <DossierStatus status={d.status} label={d.statusLabel} />
                  {d.clock ? <ClockBadge clock={d.clock} compact /> : <span className="text-muted-foreground text-xs">{since(d.updatedAt)}</span>}
                </span>
              </span>
              <span className="hidden shrink-0 flex-col items-end gap-1 sm:flex">
                <DossierStatus status={d.status} label={d.statusLabel} />
                {d.clock ? <ClockBadge clock={d.clock} compact /> : <span className="text-muted-foreground text-xs">{since(d.updatedAt)}</span>}
              </span>
              <ChevronRight className="text-muted-foreground size-4 shrink-0 opacity-0 transition-opacity group-hover:opacity-100" />
            </Link>
          </li>
        );
      })}
    </ul>
  );
}
