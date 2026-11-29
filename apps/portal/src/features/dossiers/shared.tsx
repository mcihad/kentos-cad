// Dossiers as the lists show them (docs/adr/9000 §5): the place said as surveyors say it ("412 ada 7 parsel"), the
// legal deadline's days, the columns each side reads, and a mark on the rows waiting for the reader.
import { AlarmClock, CalendarClock, Inbox, Send } from 'lucide-react';
import type { DossierDirection, DossierSite, DossierSummary, LegalClock } from '@/api/types';
import type { Column } from '@/components/data-table';
import { StatusBadge } from '@/components/status-badge';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { statusTone } from '@/lib/catalog';
import { day, daysLeft, daysUntil, since } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useCatalog } from '@/hooks/use-session';
import { professionLabel } from '@/lib/catalog';

export { CLOSED, OPEN } from './list-search';

/** "Cumhuriyet Mahallesi, 412 ada 7 parsel". */
export function siteText(site: DossierSite): string {
  const parts: string[] = [];
  if (site.neighbourhood) parts.push(site.neighbourhood);
  const parcel = [site.block ? `${site.block} ada` : '', site.parcel ? `${site.parcel} parsel` : ''].filter(Boolean).join(' ');
  if (parcel) parts.push(parcel);
  if (!parts.length && site.address) parts.push(site.address);
  if (!parts.length) parts.push([site.district, site.province].filter(Boolean).join(', '));
  return parts.filter(Boolean).join(', ');
}

export function DossierStatus({ status, label }: { status: string; label: string }) {
  const catalog = useCatalog();
  return <StatusBadge tone={statusTone(catalog, status)}>{label}</StatusBadge>;
}

function dueTone(left: number) {
  return left < 0 ? 'text-destructive' : left <= 3 ? 'text-warning-foreground' : 'text-muted-foreground';
}

/** A legal deadline running for the municipality (İmar Kanunu m.22, m.30): its days, its rule on hover. */
export function ClockBadge({ clock, compact = false }: { clock: LegalClock; compact?: boolean }) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span className={cn('inline-flex items-center gap-1.5 text-sm font-medium whitespace-nowrap', dueTone(clock.daysLeft))}>
          <AlarmClock className="size-3.5" />
          {daysLeft(clock.daysLeft)}
        </span>
      </TooltipTrigger>
      <TooltipContent className="max-w-xs">
        <p className="font-medium">
          {clock.label}: {day(clock.dueOn)}
        </p>
        {!compact && <p className="opacity-80">{clock.basis}</p>}
      </TooltipContent>
    </Tooltip>
  );
}

function Due({ d }: { d: DossierSummary }) {
  if (!d.dueOn) return <span className="text-muted-foreground">—</span>;
  const left = daysUntil(d.dueOn);
  const closed = ['completed', 'cancelled', 'declined'].includes(d.status);
  return (
    <div className="grid leading-tight">
      <span className="inline-flex items-center gap-1.5 whitespace-nowrap">
        <CalendarClock className="text-muted-foreground size-3.5" />
        {day(d.dueOn)}
      </span>
      {!closed && <span className={cn('text-xs', dueTone(left))}>{daysLeft(left)}</span>}
    </div>
  );
}

function Num({ d }: { d: DossierSummary }) {
  return (
    <span className="tabular inline-flex items-center gap-2 font-medium whitespace-nowrap">
      <span className={cn('size-2 rounded-full', d.awaitingMe ? 'bg-primary' : 'bg-transparent')} title={d.awaitingMe ? 'Sıra sizde' : undefined} />
      {d.number ?? <span className="text-muted-foreground font-normal">Taslak</span>}
    </span>
  );
}

function Title({ d, icon = false }: { d: DossierSummary; icon?: boolean }) {
  const site = siteText(d.site);
  const Icon = d.direction === 'application' ? Inbox : Send;
  return (
    <div className="flex min-w-0 items-start gap-3">
      {icon && (
        <span className="bg-muted text-muted-foreground mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-lg" title={d.direction === 'application' ? 'Başvuru' : 'Aktarım'}>
          <Icon className="size-4" />
        </span>
      )}
      <div className="grid min-w-0 leading-tight">
        <span className="truncate font-medium">{d.title}</span>
        <span className="text-muted-foreground truncate text-xs">{site ? `${d.kindLabel} · ${site}` : d.kindLabel}</span>
      </div>
    </div>
  );
}

function Professional({ d }: { d: DossierSummary }) {
  const catalog = useCatalog();
  return (
    <div className="grid leading-tight">
      <span className="truncate">{d.professionalName}</span>
      <span className="text-muted-foreground truncate text-xs">{professionLabel(catalog, d.profession)}</span>
    </div>
  );
}

export type Reader = 'municipality' | 'professional';

/** The columns a reader reads of a list: a municipality its applicant and deadline, a professional the municipality. */
export function dossierColumns(reader: Reader, direction: DossierDirection | null): Column<DossierSummary>[] {
  const no: Column<DossierSummary> = { id: 'number', header: 'No', size: 120, cell: ({ row }) => <Num d={row.original} /> };
  const status: Column<DossierSummary> = {
    id: 'status',
    header: 'Durum',
    size: 150,
    cell: ({ row }) => <DossierStatus status={row.original.status} label={row.original.statusLabel} />,
  };
  const updated: Column<DossierSummary> = {
    id: 'updated',
    header: 'Son değişiklik',
    size: 130,
    cell: ({ row }) => <span className="text-muted-foreground tabular whitespace-nowrap">{since(row.original.updatedAt)}</span>,
  };
  const professional: Column<DossierSummary> = { id: 'professional', header: 'Meslek mensubu', size: 190, cell: ({ row }) => <Professional d={row.original} /> };
  const municipality: Column<DossierSummary> = { id: 'tenant', header: 'Belediye', size: 180, cell: ({ row }) => <span className="truncate">{row.original.tenantName}</span> };
  const due: Column<DossierSummary> = { id: 'due', header: 'Teslim günü', size: 150, cell: ({ row }) => <Due d={row.original} /> };
  if (reader === 'municipality' && direction === 'application') {
    return [
      no,
      { id: 'title', header: 'Başvuru', cell: ({ row }) => <Title d={row.original} /> },
      professional,
      status,
      {
        id: 'clock',
        header: 'Yasal süre',
        size: 140,
        cell: ({ row }) => (row.original.clock ? <ClockBadge clock={row.original.clock} compact /> : <span className="text-muted-foreground">—</span>),
      },
      {
        id: 'assignee',
        header: 'Sorumlu',
        size: 150,
        cell: ({ row }) => row.original.assigneeName ?? <span className="text-muted-foreground">Atanmadı</span>,
      },
      updated,
    ];
  }
  if (reader === 'municipality' && direction === 'transfer') {
    return [no, { id: 'title', header: 'İş', cell: ({ row }) => <Title d={row.original} /> }, professional, status, due, updated];
  }
  if (reader === 'professional' && direction === 'application') {
    return [no, { id: 'title', header: 'Başvuru', cell: ({ row }) => <Title d={row.original} /> }, municipality, status, updated];
  }
  if (reader === 'professional' && direction === 'transfer') {
    return [no, { id: 'title', header: 'İş', cell: ({ row }) => <Title d={row.original} /> }, municipality, status, due, updated];
  }
  return [
    no,
    { id: 'title', header: 'Dosya', cell: ({ row }) => <Title d={row.original} icon /> },
    reader === 'municipality' ? professional : municipality,
    status,
    updated,
  ];
}
