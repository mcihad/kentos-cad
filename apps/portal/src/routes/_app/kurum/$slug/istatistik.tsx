// A municipality's figures for a period (docs/adr/9000 §22): what came in and was decided, how fast, what waits and
// what is late, by month, kind and person in charge; its fees. The workbook (Excel, CSV) is the server's; the PDF is
// this page printed (the print style leaves the portal's frame out), so Turkish letters need no font on the server.
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { createFileRoute, useNavigate } from '@tanstack/react-router';
import { Clock3, Download, Hourglass, Inbox, Printer, Receipt, Stamp } from 'lucide-react';
import { useState } from 'react';
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from 'recharts';
import { z } from 'zod';
import { query as qs } from '@/api/client';
import { statisticsQuery } from '@/api/queries';
import type { PortalStatistics, StatisticsAssigneeRow, StatisticsKindRow } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { Page, PageHeader, Section } from '@/components/page';
import { StatCard } from '@/components/stat-card';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { type ChartConfig, ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent } from '@/components/ui/chart';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Skeleton } from '@/components/ui/skeleton';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { AccessError } from '@/lib/errors';
import { DatePicker } from '@/components/date-picker';
import { day, decimal, money } from '@/lib/format';

const MONTHS = ['Ocak', 'Şubat', 'Mart', 'Nisan', 'Mayıs', 'Haziran', 'Temmuz', 'Ağustos', 'Eylül', 'Ekim', 'Kasım', 'Aralık'];

const iso = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;

type Preset = 'yil' | '12ay' | 'ay' | 'gecen';

/** The period presets: this year, the last twelve months, this month, last year. */
function presets(): { key: Preset; label: string; from: string; to: string }[] {
  const now = new Date();
  const y = now.getFullYear();
  return [
    { key: 'yil', label: 'Bu yıl', from: `${y}-01-01`, to: iso(now) },
    { key: '12ay', label: 'Son 12 ay', from: iso(new Date(y, now.getMonth() - 11, 1)), to: iso(now) },
    { key: 'ay', label: 'Bu ay', from: iso(new Date(y, now.getMonth(), 1)), to: iso(now) },
    { key: 'gecen', label: 'Geçen yıl', from: `${y - 1}-01-01`, to: `${y - 1}-12-31` },
  ];
}

const dateText = z.string().regex(/^\d{4}-\d{2}-\d{2}$/);

export const Route = createFileRoute('/_app/kurum/$slug/istatistik')({
  validateSearch: z.object({
    donem: z.enum(['yil', '12ay', 'ay', 'gecen']).optional().catch(undefined),
    baslangic: dateText.optional().catch(undefined),
    bitis: dateText.optional().catch(undefined),
  }),
  beforeLoad: ({ context }) => {
    if (context.org.category !== 'municipality') throw new AccessError('Sayfa bulunamadı', 'İstatistikler belediyeler içindir.');
  },
  staticData: { crumb: 'İstatistikler' },
  component: Statistics,
});

function days(x: number | null): string {
  return x == null ? '—' : `${decimal(x)} gün`;
}

const chartConfig = {
  received: { label: 'Gelen başvuru', color: 'var(--chart-1)' },
  decided: { label: 'Karara bağlanan', color: 'var(--chart-2)' },
} satisfies ChartConfig;

function MonthChart({ s }: { s: PortalStatistics }) {
  const rows = s.byMonth.map((m) => {
    const [y, mo] = m.month.split('-').map(Number);
    return { month: MONTHS[mo - 1].slice(0, 3), title: `${MONTHS[mo - 1]} ${y}`, received: m.received, decided: m.decided };
  });
  return (
    <div className="flex flex-col gap-4 p-5">
      <ChartContainer config={chartConfig} className="aspect-auto h-72 w-full" aria-label="Aylara göre gelen ve karara bağlanan başvurular">
        <BarChart data={rows} barGap={2} margin={{ top: 8, right: 8, bottom: 0, left: -12 }}>
          <CartesianGrid vertical={false} strokeDasharray="3 3" />
          <XAxis dataKey="month" tickLine={false} axisLine={false} tickMargin={8} />
          <YAxis allowDecimals={false} tickLine={false} axisLine={false} width={40} />
          <ChartTooltip cursor={{ fill: 'var(--muted)', opacity: 0.6 }} content={<ChartTooltipContent labelKey="title" indicator="dot" />} />
          <ChartLegend content={<ChartLegendContent />} itemSorter={null} />
          <Bar dataKey="received" fill="var(--color-received)" radius={[4, 4, 0, 0]} maxBarSize={28} />
          <Bar dataKey="decided" fill="var(--color-decided)" radius={[4, 4, 0, 0]} maxBarSize={28} />
        </BarChart>
      </ChartContainer>
      <Collapsible>
        <CollapsibleTrigger asChild>
          <Button variant="link" size="sm" className="px-0">
            Tablo olarak göster
          </Button>
        </CollapsibleTrigger>
        <CollapsibleContent>
          <table className="mt-2 w-full max-w-lg text-sm">
            <thead className="text-muted-foreground border-b text-left">
              <tr>
                <th className="py-2 font-medium">Ay</th>
                <th className="py-2 text-right font-medium">Gelen</th>
                <th className="py-2 text-right font-medium">Karara bağlanan</th>
              </tr>
            </thead>
            <tbody className="divide-y">
              {rows.map((r) => (
                <tr key={r.title}>
                  <td className="py-1.5">{r.title}</td>
                  <td className="tabular py-1.5 text-right">{r.received}</td>
                  <td className="tabular py-1.5 text-right">{r.decided}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </CollapsibleContent>
      </Collapsible>
    </div>
  );
}

const num = (n: number) => <span className="tabular">{n}</span>;
const right = { headerClassName: 'text-right whitespace-nowrap', cellClassName: 'text-right' };

const kindColumns: Column<StatisticsKindRow>[] = [
  { id: 'label', header: 'Tür', cell: ({ row }) => row.original.label },
  { id: 'received', header: 'Gelen', size: 80, meta: right, cell: ({ row }) => num(row.original.received) },
  { id: 'approved', header: 'Onay', size: 80, meta: right, cell: ({ row }) => num(row.original.approved) },
  { id: 'rejected', header: 'Ret', size: 70, meta: right, cell: ({ row }) => num(row.original.rejected) },
  { id: 'avg', header: 'Ort. karar', size: 110, meta: right, cell: ({ row }) => <span className="tabular">{days(row.original.averageDecisionDays)}</span> },
];

const assigneeColumns: Column<StatisticsAssigneeRow>[] = [
  { id: 'name', header: 'Sorumlu', cell: ({ row }) => row.original.name },
  { id: 'open', header: 'Açık', size: 80, meta: right, cell: ({ row }) => num(row.original.open) },
  { id: 'decided', header: 'Karara bağlanan', size: 150, meta: right, cell: ({ row }) => num(row.original.decided) },
];

function Statistics() {
  const { org } = Route.useRouteContext();
  const search = Route.useSearch();
  const navigate = useNavigate();
  const all = presets();
  const custom = Boolean(search.baslangic && search.bitis);
  const preset = all.find((p) => p.key === (search.donem ?? 'yil')) ?? all[0];
  const from = custom ? search.baslangic! : preset.from;
  const to = custom ? search.bitis! : preset.to;
  const stats = useQuery({ ...statisticsQuery(org.tenantId, from, to), placeholderData: keepPreviousData });
  const s = stats.data;
  const [range, setRange] = useState({ from, to });
  const file = (format: string) => `/v1/tenants/${org.tenantId}/portal/statistics/export${qs({ format, from, to })}`;

  return (
    <Page className="print:max-w-none print:p-0">
      <PageHeader
        title="İstatistikler"
        description={`${org.tenantName}: dönemde gelen ve karara bağlanan başvurular, süreler, açık işler ve harçlar.`}
        actions={
          <div className="flex flex-wrap gap-2 print:hidden">
            <Button variant="outline" asChild>
              <a href={file('xlsx')}>
                <Download /> Excel
              </a>
            </Button>
            <Button variant="outline" asChild>
              <a href={file('csv')}>
                <Download /> CSV
              </a>
            </Button>
            <Button variant="secondary" onClick={() => window.print()}>
              <Printer /> Yazdır / PDF
            </Button>
          </div>
        }
      />
      <Card className="flex flex-col gap-3 p-3 lg:flex-row lg:items-center print:hidden">
        <ToggleGroup
          type="single"
          variant="outline"
          value={custom ? '' : preset.key}
          onValueChange={(v) => {
            if (!v) return;
            const p = all.find((x) => x.key === v);
            if (p) setRange({ from: p.from, to: p.to });
            void navigate({ to: '.', search: { donem: v === 'yil' ? undefined : (v as Preset) } });
          }}
          aria-label="Dönem"
        >
          {all.map((p) => (
            <ToggleGroupItem key={p.key} value={p.key} className="px-3">
              {p.label}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <form
          className="flex flex-wrap items-center gap-2 lg:ml-auto"
          onSubmit={(e) => {
            e.preventDefault();
            if (range.from && range.to) void navigate({ to: '.', search: { baslangic: range.from, bitis: range.to } });
          }}
        >
          <DatePicker value={range.from} onChange={(v) => setRange((r) => ({ ...r, from: v }))} className="h-9 w-44" aria-label="Başlangıç" />
          <span className="text-muted-foreground">–</span>
          <DatePicker value={range.to} onChange={(v) => setRange((r) => ({ ...r, to: v }))} className="h-9 w-44" aria-label="Bitiş" />
          <Button type="submit" variant="outline" className="h-9">
            Uygula
          </Button>
        </form>
      </Card>
      <p className="hidden text-lg font-semibold print:block">
        {org.tenantName} · İstatistikler · {day(from)} – {day(to)}
      </p>
      {!s ? (
        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-5">
          {[0, 1, 2, 3, 4].map((i) => (
            <Skeleton key={i} className="h-32" />
          ))}
        </div>
      ) : (
        <>
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-5">
            <StatCard label="Gelen başvuru" value={s.received} icon={Inbox} hint={`${day(s.from)} – ${day(s.to)}`} />
            <StatCard label="Karara bağlanan" value={s.decided} icon={Stamp} hint={`${s.approved} onay · ${s.rejected} ret · ${s.withdrawn} geri çekildi`} />
            <StatCard
              label="Ortalama karar süresi"
              value={days(s.averageDecisionDays)}
              icon={Clock3}
              hint={`Ortanca ${days(s.medianDecisionDays)} · ${s.averageRounds == null ? '—' : decimal(s.averageRounds)} tur`}
            />
            <StatCard
              label="Açık başvuru"
              value={s.openNow}
              icon={Hourglass}
              tone={s.overdueNow ? 'danger' : 'default'}
              hint={s.overdueNow ? `${s.overdueNow} başvurunun yasal süresi geçti` : 'Yasal süresi geçen yok'}
            />
            <StatCard
              label="Harç ve ücret"
              value={money(s.feesAssessed)}
              icon={Receipt}
              hint={`${money(s.feesPaid)} tahsil edildi`}
              className="sm:col-span-2 lg:col-span-2 2xl:col-span-1"
            />
          </div>
          <Section title="Aylara göre" description="Dönemde gelen ve karara bağlanan başvurular">
            <MonthChart s={s} />
          </Section>
          <div className="grid gap-6 xl:grid-cols-2">
            <Section title="Türlere göre" description="Gelen başvurular ve kararlar, türüne göre">
              <DataTable columns={kindColumns} data={s.byKind} paged={false} getRowId={(k) => k.kind} emptyMessage="Bu dönemde başvuru yok." />
            </Section>
            <Section title="Sorumlulara göre" description={`Aktarım: ${s.transfersSent} gönderildi, ${s.transfersCompleted} tamamlandı`}>
              <DataTable columns={assigneeColumns} data={s.byAssignee} paged={false} getRowId={(a) => a.name} emptyMessage="Açık ya da karara bağlanmış başvuru yok." />
            </Section>
          </div>
        </>
      )}
    </Page>
  );
}
