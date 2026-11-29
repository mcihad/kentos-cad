// A professional's overview (docs/adr/9000 §5): where their applications and the work sent to them stand, what waits
// for them, and their chamber check.
import { useSuspenseQuery } from '@tanstack/react-query';
import { Link, createFileRoute, useRouter } from '@tanstack/react-router';
import { CircleCheckBig, Inbox, Plus, Send, Stamp } from 'lucide-react';
import { proDossiersQuery, proSummaryQuery } from '@/api/queries';
import { DataTable } from '@/components/data-table';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader, Section } from '@/components/page';
import { StatCard } from '@/components/stat-card';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { DossierItems } from '@/features/dossiers/dossier-items';
import { StatusBreakdown } from '@/features/dossiers/status-breakdown';
import { dossierColumns } from '@/features/dossiers/shared';
import { useMe } from '@/hooks/use-session';
import { ChamberCheck } from '@/features/pro/chamber-check';
import { countOf } from '@/lib/nav';

const awaitingAsk = { awaiting: true, limit: 6 } as const;

export const Route = createFileRoute('/_app/mesleki/')({
  loader: ({ context }) =>
    Promise.all([context.queryClient.ensureQueryData(proSummaryQuery), context.queryClient.ensureQueryData(proDossiersQuery(awaitingAsk))]),
  component: ProDashboard,
});

function ProDashboard() {
  const me = useMe();
  const router = useRouter();
  const s = useSuspenseQuery(proSummaryQuery).data;
  const awaiting = useSuspenseQuery(proDossiersQuery(awaitingAsk)).data;
  const first = (me.professional?.displayName ?? me.user.displayName).split(/\s+/)[0];
  const open = (d: { id: string }) => router.history.push(`/mesleki/dosya/${d.id}`);
  return (
    <Page>
      <PageHeader
        title={`Hoş geldiniz, ${first}`}
        description="Başvurularınız ve size aktarılan işler tek yerde: sıranın kimde olduğu, belediyenin ne istediği, ne zaman."
        actions={
          <Button asChild>
            <Link to="/mesleki/basvurular/yeni">
              <Plus /> Yeni başvuru
            </Link>
          </Button>
        }
      />
      <ChamberCheck />
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          label="Sıra sizde"
          value={s.awaiting}
          icon={Inbox}
          tone={s.awaiting ? 'warning' : 'default'}
          hint="Düzeltme, üstlenme ya da teslim bekleyen"
          link={{ to: '/mesleki/basvurular', search: { liste: 'sira' } }}
        />
        <StatCard
          label="Belediyede incelenen"
          value={countOf(s, 'application', ['submitted', 'in_review'])}
          icon={Stamp}
          hint="Gönderdiğiniz, karar bekleyen başvurular"
          link={{ to: '/mesleki/basvurular', search: { liste: 'acik' } }}
        />
        <StatCard
          label="Açık işler"
          value={countOf(s, 'transfer', ['sent', 'accepted', 'revision_requested', 'delivered'])}
          icon={Send}
          hint={`${countOf(s, 'transfer', ['sent'])} iş üstlenmenizi bekliyor`}
          link={{ to: '/mesleki/isler', search: { liste: 'acik' } }}
        />
        <StatCard
          label="Sonuçlanan"
          value={countOf(s, 'application', ['approved']) + countOf(s, 'transfer', ['completed'])}
          icon={CircleCheckBig}
          tone="success"
          hint="Onaylanan başvurular ve tamamlanan işler"
        />
      </div>
      <div className="grid gap-6 xl:grid-cols-3">
        <Section
          className="xl:col-span-2"
          title="Sırası sizde olanlar"
          description="Belediyenin sizden beklediği adımlar"
          action={
            <Button variant="ghost" size="sm" asChild>
              <Link to="/mesleki/basvurular" search={{ liste: 'sira' }}>
                Tümünü gör
              </Link>
            </Button>
          }
        >
          <DossierItems
            items={awaiting.items}
            hrefOf={(d) => `/mesleki/dosya/${d.id}`}
            counterpart={(d) => d.tenantName}
            empty={<ListEmpty icon={CircleCheckBig} title="Bekleyen dosya yok" description="Sırası sizde olan bütün dosyalar işlendi." />}
          />
        </Section>
        <Section title="Durum dağılımı" description="Dosyalarınızın bugünkü durumu" contentClassName="pb-1">
          <Tabs defaultValue="application" className="gap-0">
            <div className="px-5 pt-4">
              <TabsList className="w-full">
                <TabsTrigger value="application">Başvurular</TabsTrigger>
                <TabsTrigger value="transfer">İşler</TabsTrigger>
              </TabsList>
            </div>
            <TabsContent value="application">
              <StatusBreakdown summary={s} direction="application" />
            </TabsContent>
            <TabsContent value="transfer">
              <StatusBreakdown summary={s} direction="transfer" />
            </TabsContent>
          </Tabs>
        </Section>
      </div>
      <Section title="Son değişen dosyalar" description="Başvurularınız ve işleriniz, en son değişen önce">
        <DataTable
          columns={dossierColumns('professional', null)}
          data={s.recent}
          paged={false}
          getRowId={(d) => d.id}
          onRowClick={open}
          emptyMessage={<ListEmpty icon={Inbox} title="Henüz dosyanız yok" description="Bir belediyeye başvurduğunuzda ya da size iş aktarıldığında burada görünür." />}
        />
      </Section>
    </Page>
  );
}
