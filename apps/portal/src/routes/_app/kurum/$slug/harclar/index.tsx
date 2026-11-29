// A municipality's fees and charges (docs/adr/9003): its yearly tariffs (the law's fees at its group's amounts, its
// council's charges), kept as data so a new fee is a new item, not a change to the program. One tariff is in force at a
// time; next year's is this year's copied and revalued. Its admins write them, its members read them.
import { useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute, useRouter } from '@tanstack/react-router';
import { CircleCheckBig, Plus, Receipt, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { feeSchedulesQuery } from '@/api/queries';
import type { FeeSchedule } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { NewTariffDialog } from '@/features/fees/dialogs';
import { ScheduleState, period } from '@/features/fees/schedule';
import { isOrgAdmin } from '@/lib/contexts';
import { moment } from '@/lib/format';

export const Route = createFileRoute('/_app/kurum/$slug/harclar/')({
  loader: ({ context }) => context.queryClient.ensureQueryData(feeSchedulesQuery(context.org.tenantId)),
  component: Tariffs,
});

const columns: Column<FeeSchedule>[] = [
  {
    id: 'name',
    header: 'Tarife',
    cell: ({ row }) => (
      <div className="grid leading-tight">
        <span className="font-medium">{row.original.name}</span>
        <span className="text-muted-foreground text-xs">{row.original.decision ?? 'Dayanak karar yazılmadı'}</span>
      </div>
    ),
  },
  { id: 'year', header: 'Yıl', size: 80, cell: ({ row }) => <span className="tabular">{row.original.year}</span> },
  { id: 'period', header: 'Yürürlük', size: 220, cell: ({ row }) => <span className="tabular">{period(row.original)}</span> },
  {
    id: 'items',
    header: 'Kalem',
    size: 80,
    meta: { headerClassName: 'text-right whitespace-nowrap', cellClassName: 'text-right' },
    cell: ({ row }) => <span className="tabular">{row.original.definition.items.length}</span>,
  },
  { id: 'state', header: 'Durum', size: 130, cell: ({ row }) => <ScheduleState s={row.original} /> },
  {
    id: 'updated',
    header: 'Son değişiklik',
    size: 190,
    cell: ({ row }) => (
      <div className="grid leading-tight">
        <span className="tabular text-sm">{moment(row.original.updatedAt)}</span>
        <span className="text-muted-foreground text-xs">{row.original.updatedByName}</span>
      </div>
    ),
  },
];

function Tariffs() {
  const { org } = Route.useRouteContext();
  const router = useRouter();
  const list = useSuspenseQuery(feeSchedulesQuery(org.tenantId)).data;
  const [making, setMaking] = useState(false);
  const admin = isOrgAdmin(org);
  const active = list.find((s) => s.state === 'active');
  // From October on, the new tariff is next year's.
  const year = new Date().getFullYear() + (new Date().getMonth() >= 9 ? 1 : 0);
  const create = admin && (
    <Button onClick={() => setMaking(true)}>
      <Plus /> Yeni tarife
    </Button>
  );
  return (
    <Page>
      <PageHeader
        title="Harç ve ücretler"
        description="Yılın harç ve ücret tarifesi: harçlar 2464 sayılı Kanun’un ve belediyenizin grubu için belirlenen tutarlardır, ücretler meclis tarifesidir. Yürürlükteki tarife başvurulara tahakkukta kullanılır."
        actions={create}
      />
      {active ? (
        <Alert className="border-success/30 bg-success/5">
          <CircleCheckBig className="text-success-foreground" />
          <AlertTitle>Yürürlükte: {active.name}</AlertTitle>
          <AlertDescription>
            {period(active)}
            {active.decision ? ` · ${active.decision}` : ''} · {active.definition.items.length} kalem
          </AlertDescription>
        </Alert>
      ) : (
        list.length > 0 && (
          <Alert className="border-warning/30 bg-warning/5">
            <TriangleAlert className="text-warning-foreground" />
            <AlertTitle>Yürürlükte tarife yok.</AlertTitle>
            <AlertDescription>Başvurulara harç tahakkuk edilemez; bir taslağı yürürlüğe koyun.</AlertDescription>
          </Alert>
        )
      )}
      <Card className="gap-0 overflow-hidden py-0">
        <DataTable
          columns={columns}
          data={list}
          getRowId={(s) => s.id}
          onRowClick={(s) => router.history.push(`/kurum/${org.tenantSlug}/harclar/${s.id}`)}
          emptyMessage={
            <ListEmpty
              icon={Receipt}
              title="Henüz ücret tarifesi yok"
              description="Yılın harç ve ücretlerini buraya yazın; başvurulara tahakkuk bu tarifeyle yapılır."
              action={create || undefined}
            />
          }
        />
      </Card>
      {making && <NewTariffDialog tenant={org.tenantId} slug={org.tenantSlug} year={year} onClose={() => setMaking(false)} />}
    </Page>
  );
}
