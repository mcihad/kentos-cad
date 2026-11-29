// One dossier's page, the same for both sides (docs/adr/9000 §5): where it stands in its flow, what waits for whom,
// its legal deadline, its packages, conversation and timeline, its particulars, the documents its kind is usually
// sent with, and the other side. The steps shown are the ones the server allows the reader now.
import { useSuspenseQuery } from '@tanstack/react-query';
import { Link, useNavigate } from '@tanstack/react-router';
import { ArrowLeft, BadgeCheck, Building2, CircleAlert, CircleCheckBig, Clock3, Info, MapPin, TriangleAlert, Users } from 'lucide-react';
import type { ReactNode } from 'react';
import { dossierQuery } from '@/api/queries';
import type { DossierDetail } from '@/api/types';
import { Page } from '@/components/page';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Card } from '@/components/ui/card';
import { LineTabsList } from '@/components/line-tabs';
import { Tabs, TabsContent, TabsTrigger } from '@/components/ui/tabs';
import { useCatalog } from '@/hooks/use-session';
import { professionLabel } from '@/lib/catalog';
import { moment } from '@/lib/format';
import { DossierStatus, siteText } from '@/features/dossiers/shared';
import { type DossierTab, type Reader, listOf } from './search';
import { DossierActions } from './actions';
import { Fees } from './fees';
import { Packages } from './packages';
import { ChecklistCard, FactsCard, LiveProjectCard, OfficeCard, PartyCard, StatusCard } from './side-panels';
import { DossierSteps } from './steps';
import { DossierHistory, Thread } from './thread';

/** What the reader should know before anything else on the page. */
function Notices({ d }: { d: DossierDetail }) {
  const s = d.summary;
  const last = (kind: string) => [...d.messages].reverse().find((m) => m.kind === kind);
  const out: ReactNode[] = [];
  if (s.status === 'draft') {
    out.push(
      <Alert key="draft">
        <Info />
        <AlertTitle>Bu bir taslak; {d.side === 'professional' ? 'belediye' : 'meslek mensubu'} henüz görmüyor.</AlertTitle>
        <AlertDescription>
          {d.side === 'professional'
            ? 'Paketi hazırlayın, belge listesine bakın ve başvuruyu gönderin.'
            : 'Aktaracağınız projeyi ve belgeleri pakete ekleyip işi gönderin.'}
        </AlertDescription>
      </Alert>,
    );
  }
  if (s.status === 'changes_requested' || s.status === 'revision_requested') {
    const m = last('deficiency');
    out.push(
      <Alert key="changes" className="border-warning/30 bg-warning/5">
        <TriangleAlert className="text-warning-foreground" />
        <AlertTitle>{d.side === 'professional' ? 'Belediye düzeltme istedi.' : 'Düzeltme istendi; meslek mensubunun yeni sürümü bekleniyor.'}</AlertTitle>
        {m && <AlertDescription className="whitespace-pre-wrap">{m.body}</AlertDescription>}
      </Alert>,
    );
  }
  if (s.status === 'approved' || s.status === 'completed') {
    const m = last('decision');
    out.push(
      <Alert key="done" className="border-success/30 bg-success/5">
        <CircleCheckBig className="text-success-foreground" />
        <AlertTitle>{s.status === 'approved' ? 'Başvuru onaylandı.' : 'İş tamamlandı.'}</AlertTitle>
        {m && <AlertDescription className="whitespace-pre-wrap">{m.body}</AlertDescription>}
      </Alert>,
    );
  }
  if (['rejected', 'declined', 'cancelled'].includes(s.status)) {
    const m = last('decision');
    out.push(
      <Alert key="stopped" variant="destructive">
        <CircleAlert />
        <AlertTitle>{s.statusLabel}</AlertTitle>
        {m && <AlertDescription className="whitespace-pre-wrap">{m.body}</AlertDescription>}
      </Alert>,
    );
  }
  return out.length ? <div className="flex flex-col gap-3">{out}</div> : null;
}

function Meta({ icon: Icon, children }: { icon: typeof MapPin; children: ReactNode }) {
  return (
    <span className="text-muted-foreground inline-flex items-center gap-1.5 text-sm">
      <Icon className="size-3.5" />
      {children}
    </span>
  );
}

export function DossierPage({ reader, id, slug, tab }: { reader: Reader; id: string; slug?: string; tab?: DossierTab }) {
  const d = useSuspenseQuery(dossierQuery(id)).data;
  const catalog = useCatalog();
  const navigate = useNavigate();
  const s = d.summary;
  const application = s.direction === 'application';
  const { label: listLabel, href: listHref } = listOf(reader, s.direction, slug);
  const counterpart = reader === 'municipality' ? `${s.professionalName}, ${professionLabel(catalog, s.profession)}` : s.tenantName;
  const site = siteText(s.site);
  const feesShown = application && (d.side === 'municipality' || d.feeCount > 0);
  const current = tab === 'harc' && !feesShown ? 'paket' : (tab ?? 'paket');

  return (
    <Page className="max-w-[1500px]">
      <div className="flex flex-col gap-4">
        <Link to={listHref} className="text-muted-foreground hover:text-foreground inline-flex w-fit items-center gap-1.5 text-sm">
          <ArrowLeft className="size-4" /> {listLabel}
        </Link>
        <div className="flex flex-col gap-4 lg:flex-row lg:items-start lg:justify-between">
          <div className="flex min-w-0 flex-col gap-2">
            <div className="text-muted-foreground text-sm">
              <span className="tabular font-medium">{s.number ? `${application ? 'Başvuru' : 'Aktarım'} ${s.number}` : `${application ? 'Başvuru' : 'Aktarım'} taslağı`}</span>
              {' · '}
              {s.kindLabel}
            </div>
            <h1 className="text-2xl font-semibold tracking-tight text-balance">{s.title}</h1>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
              <DossierStatus status={s.status} label={s.statusLabel} />
              <Meta icon={reader === 'municipality' ? BadgeCheck : Building2}>{counterpart}</Meta>
              {s.officeName && <Meta icon={Users}>{s.officeName} bürosu</Meta>}
              {site && <Meta icon={MapPin}>{site}</Meta>}
              <Meta icon={Clock3}>Son değişiklik {moment(s.updatedAt)}</Meta>
            </div>
          </div>
          <div className="flex shrink-0 flex-wrap items-center gap-2">
            <DossierActions dossier={d} back={listHref} />
          </div>
        </div>
      </div>
      <Card className="px-5 py-4">
        <DossierSteps dossier={d} />
      </Card>
      <Notices d={d} />
      <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_360px]">
        <Tabs
          value={current}
          onValueChange={(v) => void navigate({ to: '.', search: { sekme: v === 'paket' ? undefined : (v as DossierTab) }, replace: true })}
          className="min-w-0 gap-4"
        >
          <LineTabsList>
            <TabsTrigger value="paket">Paketler ve belgeler</TabsTrigger>
            <TabsTrigger value="yazisma" className="gap-1.5">
              Yazışma <Count n={d.messages.length} />
            </TabsTrigger>
            {feesShown && (
              <TabsTrigger value="harc" className="gap-1.5">
                Harç ve ücret <Count n={d.feeCount} />
              </TabsTrigger>
            )}
            <TabsTrigger value="gecmis" className="gap-1.5">
              Geçmiş <Count n={d.events.length} />
            </TabsTrigger>
          </LineTabsList>
          <TabsContent value="paket" className="flex flex-col gap-4">
            {d.description && (
              <Card className="gap-2 px-5 py-4">
                <h2 className="text-sm font-semibold">Açıklama</h2>
                <p className="text-sm whitespace-pre-wrap">{d.description}</p>
              </Card>
            )}
            <Packages dossier={d} />
          </TabsContent>
          <TabsContent value="yazisma">
            <Thread dossier={d} />
          </TabsContent>
          {feesShown && (
            <TabsContent value="harc">
              <Fees dossier={d} />
            </TabsContent>
          )}
          <TabsContent value="gecmis">
            <DossierHistory dossier={d} />
          </TabsContent>
        </Tabs>
        <aside className="flex flex-col gap-4">
          <StatusCard dossier={d} />
          <LiveProjectCard dossier={d} />
          <ChecklistCard dossier={d} />
          <OfficeCard dossier={d} />
          <FactsCard dossier={d} />
          <PartyCard dossier={d} />
        </aside>
      </div>
    </Page>
  );
}

function Count({ n }: { n: number }) {
  if (!n) return null;
  return <span className="bg-muted text-muted-foreground tabular rounded-full px-1.5 text-[11px] leading-4 font-medium">{n}</span>;
}
