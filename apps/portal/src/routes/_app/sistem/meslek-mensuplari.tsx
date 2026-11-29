// Professionals as the platform administrators check them (docs/adr/9000 §2): those who signed up, by the state of
// their chamber check; each opened to verify (or not, with the reason the person reads).
import { useQuery } from '@tanstack/react-query';
import { createFileRoute, useNavigate } from '@tanstack/react-router';
import { BadgeCheck } from 'lucide-react';
import { useState } from 'react';
import { z } from 'zod';
import { professionalsQuery } from '@/api/queries';
import type { ProfessionalStatus, ProfessionalView } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ReviewProfessional } from '@/features/admin/review-professional';
import { useCatalog } from '@/hooks/use-session';
import { chamberOf, professionLabel, professionalStatus } from '@/lib/catalog';
import { day, initials } from '@/lib/format';

const STATES = ['pending', 'verified', 'rejected', 'suspended'] as const;

export const Route = createFileRoute('/_app/sistem/meslek-mensuplari')({
  validateSearch: z.object({ durum: z.enum(STATES).optional().catch(undefined) }),
  staticData: { crumb: 'Meslek mensupları' },
  component: Professionals,
});

const LABEL: Record<ProfessionalStatus, string> = {
  pending: 'Doğrulama bekleyen',
  verified: 'Doğrulanmış',
  rejected: 'Onaylanmamış',
  suspended: 'Askıda',
};

function Professionals() {
  const catalog = useCatalog();
  const status = Route.useSearch().durum ?? 'pending';
  const navigate = useNavigate();
  const list = useQuery(professionalsQuery(status));
  const all = useQuery(professionalsQuery());
  const [reviewing, setReviewing] = useState<ProfessionalView | null>(null);
  const n = (s: ProfessionalStatus) => (all.data ?? []).filter((p) => p.status === s).length;

  const columns: Column<ProfessionalView>[] = [
    {
      id: 'name',
      header: 'Ad',
      cell: ({ row }) => (
        <div className="flex items-center gap-3">
          <Avatar className="size-8">
            <AvatarFallback className="text-xs">{initials(row.original.displayName)}</AvatarFallback>
          </Avatar>
          <div className="grid min-w-0 leading-tight">
            <span className="truncate font-medium">{row.original.displayName}</span>
            <span className="text-muted-foreground truncate text-xs">{row.original.email ?? 'E-postası yok'}</span>
          </div>
        </div>
      ),
    },
    {
      id: 'profession',
      header: 'Meslek',
      size: 220,
      cell: ({ row }) => (
        <div className="grid leading-tight">
          <span className="truncate">{professionLabel(catalog, row.original.profession)}</span>
          <span className="text-muted-foreground truncate text-xs">{chamberOf(catalog, row.original.profession)}</span>
        </div>
      ),
    },
    { id: 'chamberNo', header: 'Sicil no', size: 110, cell: ({ row }) => <span className="tabular">{row.original.chamberNo}</span> },
    { id: 'office', header: 'Büro', size: 180, cell: ({ row }) => row.original.officeName ?? <span className="text-muted-foreground">—</span> },
    { id: 'created', header: 'Kayıt', size: 110, cell: ({ row }) => <span className="text-muted-foreground tabular">{day(row.original.createdAt)}</span> },
    {
      id: 'status',
      header: 'Durum',
      size: 150,
      cell: ({ row }) => {
        const st = professionalStatus(catalog, row.original.status);
        return <StatusBadge tone={st.tone}>{st.label}</StatusBadge>;
      },
    },
    {
      id: 'act',
      header: '',
      size: 100,
      cell: ({ row }) => (
        <Button
          variant={row.original.status === 'pending' ? 'outline' : 'ghost'}
          size="sm"
          onClick={(e) => {
            e.stopPropagation();
            setReviewing(row.original);
          }}
        >
          {row.original.status === 'pending' ? 'İncele' : 'Aç'}
        </Button>
      ),
    },
  ];

  return (
    <Page>
      <PageHeader title="Meslek mensupları" description="Kayıt olan mimarlar ve mühendisler. Oda sicilini denetleyip doğrulayın; doğrulanmayan kişi başvuru gönderemez." />
      <Card className="gap-0 overflow-hidden py-0">
        <div className="border-b p-3">
          <Tabs value={status} onValueChange={(v) => void navigate({ to: '.', search: { durum: v === 'pending' ? undefined : (v as ProfessionalStatus) } })}>
            <TabsList className="h-9">
              {STATES.map((s) => (
                <TabsTrigger key={s} value={s} className="gap-1.5 px-3">
                  {LABEL[s]}
                  {n(s) > 0 && (
                    <span className={s === 'pending' ? 'bg-warning/15 text-warning-foreground tabular rounded-full px-1.5 text-[11px] leading-4 font-semibold' : 'bg-muted text-muted-foreground tabular rounded-full px-1.5 text-[11px] leading-4 font-medium'}>
                      {n(s)}
                    </span>
                  )}
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
        </div>
        <DataTable
          columns={columns}
          data={list.data}
          isLoading={list.isPending}
          getRowId={(p) => p.userId}
          onRowClick={(p) => setReviewing(p)}
          emptyMessage={
            <ListEmpty
              icon={BadgeCheck}
              title={status === 'pending' ? 'Bekleyen kayıt yok' : 'Kayıt yok'}
              description={status === 'pending' ? 'Yeni kayıtlar burada görünür; size bildirim de gelir.' : 'Bu durumda meslek mensubu yok.'}
            />
          }
        />
      </Card>
      {reviewing && <ReviewProfessional p={reviewing} onClose={() => setReviewing(null)} />}
    </Page>
  );
}
