// How a side's dossiers stand, status by status: a bar per status, its count beside it (a dashboard's figure).
import type { DossierDashboard } from '@/api/types';
import { useCatalog } from '@/hooks/use-session';
import { type Tone, statusTone } from '@/lib/catalog';
import { cn } from '@/lib/utils';

const BAR: Record<Tone, string> = {
  neutral: 'bg-muted-foreground/40',
  info: 'bg-info',
  warning: 'bg-warning',
  success: 'bg-success',
  danger: 'bg-destructive',
};

export function StatusBreakdown({ summary, direction }: { summary: DossierDashboard; direction: 'application' | 'transfer' }) {
  const catalog = useCatalog();
  const rows = summary.counts.filter((c) => c.direction === direction && c.count > 0).sort((a, b) => b.count - a.count);
  const max = Math.max(1, ...rows.map((r) => r.count));
  if (!rows.length) return <p className="text-muted-foreground px-5 py-6 text-sm">Henüz dosya yok.</p>;
  return (
    <ul className="flex flex-col gap-3 px-5 py-4">
      {rows.map((r) => {
        const label = catalog?.statuses.find((s) => s.code === r.status)?.label ?? r.status;
        return (
          <li key={r.status} className="grid gap-1.5">
            <div className="flex items-center justify-between text-sm">
              <span>{label}</span>
              <span className="tabular font-medium">{r.count}</span>
            </div>
            <div className="bg-muted h-1.5 overflow-hidden rounded-full">
              <div className={cn('h-full rounded-full', BAR[statusTone(catalog, r.status)])} style={{ width: `${(r.count / max) * 100}%` }} />
            </div>
          </li>
        );
      })}
    </ul>
  );
}
