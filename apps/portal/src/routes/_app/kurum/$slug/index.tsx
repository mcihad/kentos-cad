// An organisation's overview (docs/adr/9000 §5, §18). A municipality's: what waits for it, the legal deadlines close
// to running out, what is assigned to the reader, its applications and transfers. An office's: what its professionals
// share with it, what waits for the office.
import { useSuspenseQuery } from '@tanstack/react-query';
import { Link, createFileRoute, useRouter } from '@tanstack/react-router';
import { AlarmClock, CircleCheckBig, Inbox, Plus, Send, Stamp, UserRoundCheck } from 'lucide-react';
import { orgDossiersQuery, orgSummaryQuery } from '@/api/queries';
import type { DossierDashboard, DossierList, PortalMembership } from '@/api/types';
import { DataTable } from '@/components/data-table';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader, Section } from '@/components/page';
import { StatCard } from '@/components/stat-card';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { DossierItems } from '@/features/dossiers/dossier-items';
import { dossierColumns } from '@/features/dossiers/shared';
import { StatusBreakdown } from '@/features/dossiers/status-breakdown';
import { isOrgManager } from '@/lib/contexts';
import { countOf } from '@/lib/nav';

const awaitingAsk = { awaiting: true, limit: 6 } as const;

export const Route = createFileRoute('/_app/kurum/$slug/')({
  loader: ({ context }) =>
    Promise.all([
      context.queryClient.ensureQueryData(orgSummaryQuery(context.org.tenantId)),
      context.queryClient.ensureQueryData(orgDossiersQuery(context.org.tenantId, awaitingAsk)),
    ]),
  component: OrgOverview,
});

function OrgOverview() {
  const { org } = Route.useRouteContext();
  const s = useSuspenseQuery(orgSummaryQuery(org.tenantId)).data;
  const awaiting = useSuspenseQuery(orgDossiersQuery(org.tenantId, awaitingAsk)).data;
  return org.category === 'office' ? <OfficeOverview org={org} s={s} awaiting={awaiting} /> : <MunicipalityOverview org={org} s={s} awaiting={awaiting} />;
}

type Props = { org: PortalMembership; s: DossierDashboard; awaiting: DossierList };

function Breakdown({ s }: { s: DossierDashboard }) {
  return (
    <Section title="Durum dağılımı" description="Dosyaların bugünkü durumu" contentClassName="pb-1">
      <Tabs defaultValue="application" className="gap-0">
        <div className="px-5 pt-4">
          <TabsList className="w-full">
            <TabsTrigger value="application">Başvurular</TabsTrigger>
            <TabsTrigger value="transfer">Aktarımlar</TabsTrigger>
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
  );
}

function MunicipalityOverview({ org, s, awaiting }: Props) {
  const router = useRouter();
  const slug = org.tenantSlug;
  const params = { slug };
  const href = (d: { id: string }) => `/kurum/${slug}/dosya/${d.id}`;
  return (
    <Page>
      <PageHeader
        title={org.tenantName}
        description="Belediyenize gelen başvurular ve meslek mensuplarına aktardığınız işler: sıranın kimde olduğu, yasal sürelerin ne kadar kaldığı."
        actions={
          isOrgManager(org) && (
            <Button asChild>
              <Link to="/kurum/$slug/aktarimlar/yeni" params={params}>
                <Plus /> Yeni aktarım
              </Link>
            </Button>
          )
        }
      />
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          label="Sırası bizde"
          value={s.awaiting}
          icon={Inbox}
          tone={s.awaiting ? 'warning' : 'default'}
          hint="İnceleme ya da karar bekleyen dosyalar"
          link={{ to: '/kurum/$slug/basvurular', params }}
        />
        <StatCard
          label="Yasal süresi yaklaşan"
          value={s.dueSoon}
          icon={AlarmClock}
          tone={s.dueSoon ? 'danger' : 'default'}
          hint="Üç gün ya da daha az kalan, süresi geçen"
        />
        <StatCard
          label="Bana atanan"
          value={s.mine}
          icon={UserRoundCheck}
          hint="Sorumlusu olduğunuz açık dosyalar"
          link={{ to: '/kurum/$slug/basvurular', params, search: { liste: 'acik', bana: true } }}
        />
        <StatCard
          label="Açık aktarımlar"
          value={countOf(s, 'transfer', ['sent', 'accepted', 'delivered', 'revision_requested'])}
          icon={Send}
          hint={`${countOf(s, 'transfer', ['delivered'])} teslim onay bekliyor`}
          link={{ to: '/kurum/$slug/aktarimlar', params, search: { liste: 'acik' } }}
        />
      </div>
      <div className="grid gap-6 xl:grid-cols-3">
        <Section
          className="xl:col-span-2"
          title="Sırası bizde olanlar"
          description={`${countOf(s, 'application', ['submitted', 'in_review'])} başvuru incelemede, ${countOf(s, 'application', ['changes_requested'])} başvuruda düzeltme bekleniyor`}
          action={
            <Button variant="ghost" size="sm" asChild>
              <Link to="/kurum/$slug/basvurular" params={params}>
                Tümünü gör
              </Link>
            </Button>
          }
        >
          <DossierItems
            items={awaiting.items}
            hrefOf={href}
            counterpart={(d) => d.professionalName}
            empty={<ListEmpty icon={CircleCheckBig} title="Bekleyen dosya yok" description="Sırası belediyenizde olan bütün dosyalar işlendi." />}
          />
        </Section>
        <Breakdown s={s} />
      </div>
      <Section title="Son değişen dosyalar" description="Başvurular ve aktarımlar, en son değişen önce">
        <DataTable
          columns={dossierColumns('municipality', null)}
          data={s.recent}
          paged={false}
          getRowId={(d) => d.id}
          onRowClick={(d) => router.history.push(href(d))}
          emptyMessage={<ListEmpty icon={Inbox} title="Henüz dosya yok" description="Başvurular ve aktarımlar geldikçe burada görünür." />}
        />
      </Section>
    </Page>
  );
}

function OfficeOverview({ org, s, awaiting }: Props) {
  const router = useRouter();
  const slug = org.tenantSlug;
  const params = { slug };
  const href = (d: { id: string }) => `/kurum/${slug}/dosya/${d.id}`;
  return (
    <Page>
      <PageHeader title={org.tenantName} description="Büronun meslek mensuplarının büroyla paylaştığı başvurular ve belediyelerin aktardığı işler." />
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard
          label="Sırası büroda"
          value={s.awaiting}
          icon={Inbox}
          tone={s.awaiting ? 'warning' : 'default'}
          hint="Hazırlanacak, düzeltilecek ya da teslim edilecek"
          link={{ to: '/kurum/$slug/basvurular', params }}
        />
        <StatCard label="Yasal süresi yaklaşan" value={s.dueSoon} icon={AlarmClock} tone={s.dueSoon ? 'danger' : 'default'} hint="Üç gün ya da daha az kalan, süresi geçen" />
        <StatCard
          label="Açık başvurular"
          value={countOf(s, 'application', ['draft', 'submitted', 'in_review', 'changes_requested'])}
          icon={Stamp}
          hint={`${countOf(s, 'application', ['changes_requested'])} başvuruda düzeltme isteniyor`}
          link={{ to: '/kurum/$slug/basvurular', params, search: { liste: 'acik' } }}
        />
        <StatCard
          label="Açık işler"
          value={countOf(s, 'transfer', ['sent', 'accepted', 'delivered', 'revision_requested'])}
          icon={Send}
          hint="Belediyelerin aktardığı, süren işler"
          link={{ to: '/kurum/$slug/isler', params, search: { liste: 'acik' } }}
        />
      </div>
      <div className="grid gap-6 xl:grid-cols-3">
        <Section
          className="xl:col-span-2"
          title="Sırası büroda olanlar"
          description="Belediyenin büronun meslek mensuplarından beklediği adımlar"
          action={
            <Button variant="ghost" size="sm" asChild>
              <Link to="/kurum/$slug/basvurular" params={params}>
                Tümünü gör
              </Link>
            </Button>
          }
        >
          <DossierItems
            items={awaiting.items}
            hrefOf={href}
            counterpart={(d) => `${d.tenantName} · ${d.professionalName}`}
            empty={<ListEmpty icon={CircleCheckBig} title="Bekleyen dosya yok" description="Sırası büroda olan bütün dosyalar işlendi." />}
          />
        </Section>
        <Breakdown s={s} />
      </div>
      <Section title="Son değişen dosyalar" description="Büroyla paylaşılan dosyalar, en son değişen önce">
        <DataTable
          columns={dossierColumns('professional', null)}
          data={s.recent}
          paged={false}
          getRowId={(d) => d.id}
          onRowClick={(d) => router.history.push(href(d))}
          emptyMessage={<ListEmpty icon={Inbox} title="Henüz dosya yok" description="Meslek mensupları dosyalarını büroyla paylaştıkça burada görünür." />}
        />
      </Section>
    </Page>
  );
}
