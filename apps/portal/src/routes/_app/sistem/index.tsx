// The platform administrators' overview (docs/adr/9000 §3): the platform's figures, professionals waiting for their
// check, whether professionals may sign up, and what was done lately.
import { useSuspenseQuery } from '@tanstack/react-query';
import { Link, createFileRoute } from '@tanstack/react-router';
import { BadgeCheck, Building2, CircleCheckBig, Grid2x2, Hourglass, Inbox, Plus, Users } from 'lucide-react';
import { useState } from 'react';
import { eventsQuery, platformSummaryQuery, professionalsQuery } from '@/api/queries';
import type { ProfessionalView } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader, Section } from '@/components/page';
import { StatCard } from '@/components/stat-card';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { EventList } from '@/features/admin/events';
import { ReviewProfessional } from '@/features/admin/review-professional';
import { useCatalog } from '@/hooks/use-session';
import { professionLabel } from '@/lib/catalog';
import { initials, since } from '@/lib/format';

export const Route = createFileRoute('/_app/sistem/')({
  loader: ({ context }) =>
    Promise.all([
      context.queryClient.ensureQueryData(platformSummaryQuery),
      context.queryClient.ensureQueryData(professionalsQuery('pending')),
      context.queryClient.ensureQueryData(eventsQuery(8)),
    ]),
  component: AdminOverview,
});

function AdminOverview() {
  const catalog = useCatalog();
  const s = useSuspenseQuery(platformSummaryQuery).data;
  const pending = useSuspenseQuery(professionalsQuery('pending')).data;
  const events = useSuspenseQuery(eventsQuery(8)).data;
  const [reviewing, setReviewing] = useState<ProfessionalView | null>(null);
  return (
    <Page>
      <PageHeader
        title="Sistem yönetimi"
        description="Platformdaki kurumlar, hesaplar ve meslek mensupları; yapılan her işlemin kaydı."
        actions={
          <Button asChild>
            <Link to="/sistem/kurumlar" search={{ yeni: true }}>
              <Plus /> Yeni kurum
            </Link>
          </Button>
        }
      />
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        <StatCard
          label="Belediyeler"
          value={s.municipalities}
          icon={Building2}
          hint={`${s.organisations} kurum, ${s.suspendedOrganisations} askıda`}
          link={{ to: '/sistem/kurumlar' }}
        />
        <StatCard label="Meslek mensupları" value={s.professionals} icon={BadgeCheck} hint="Doğrulanmış kayıtlar" link={{ to: '/sistem/meslek-mensuplari', search: { durum: 'verified' } }} />
        <StatCard
          label="Doğrulama bekleyen"
          value={s.pendingProfessionals}
          icon={Hourglass}
          tone={s.pendingProfessionals ? 'warning' : 'default'}
          hint="Oda sicili denetlenecek kayıtlar"
          link={{ to: '/sistem/meslek-mensuplari' }}
        />
        <StatCard label="Açık dosyalar" value={s.openDossiers} icon={Inbox} hint={`Bu ay ${s.dossiersThisMonth} dosya gönderildi`} />
        <StatCard label="Hesaplar" value={s.accounts} icon={Users} hint={`${s.disabledAccounts} kapalı, ${s.activeSessions} açık oturum`} link={{ to: '/sistem/hesaplar' }} />
        <StatCard
          label="Koltuklar"
          value={
            <span className="tabular">
              {s.seatsUsed} <span className="text-muted-foreground text-lg font-normal">/ {s.seatLimit}</span>
            </span>
          }
          icon={Grid2x2}
          hint={`Kullanılan / verilen; ${s.projects} bulut projesi`}
        />
      </div>
      <div className="grid items-start gap-6 xl:grid-cols-2">
        <Section
          title="Doğrulama bekleyen meslek mensupları"
          description="Oda sicil numarasını odanın kayıtlarıyla karşılaştırıp doğrulayın"
          action={
            <Button variant="ghost" size="sm" asChild>
              <Link to="/sistem/meslek-mensuplari">Tümü</Link>
            </Button>
          }
        >
          {pending.length === 0 ? (
            <ListEmpty icon={CircleCheckBig} title="Bekleyen yok" description="Doğrulama bekleyen meslek mensubu kalmadı." />
          ) : (
            <ul className="divide-y">
              {pending.slice(0, 6).map((p) => (
                <li key={p.userId} className="flex items-center gap-3 px-5 py-3">
                  <Avatar className="size-9">
                    <AvatarFallback className="text-xs">{initials(p.displayName)}</AvatarFallback>
                  </Avatar>
                  <div className="grid min-w-0 flex-1 leading-tight">
                    <span className="truncate text-sm font-medium">{p.displayName}</span>
                    <span className="text-muted-foreground truncate text-xs">
                      {professionLabel(catalog, p.profession)} · sicil no {p.chamberNo} · {since(p.createdAt)} kayıt oldu
                    </span>
                  </div>
                  <Button variant="outline" size="sm" onClick={() => setReviewing(p)}>
                    İncele
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </Section>
        <div className="flex flex-col gap-6">
          <Section
            title="Meslek mensubu kaydı"
            action={
              <Button variant="ghost" size="sm" asChild>
                <Link to="/sistem/ayarlar">Ayarlar</Link>
              </Button>
            }
            contentClassName="flex items-start gap-3 p-5"
          >
            <StatusBadge tone={s.signupOpen ? 'success' : 'neutral'}>{s.signupOpen ? 'Açık' : 'Kapalı'}</StatusBadge>
            <p className="text-muted-foreground text-sm">
              {s.signupOpen
                ? 'Mimarlar ve mühendisler kendi hesaplarını açabiliyor; doğrulanana kadar başvuru gönderemezler.'
                : 'Meslek mensubu hesaplarını yalnız yöneticiler açıyor.'}
            </p>
          </Section>
          <Section
            title="Son işlemler"
            action={
              <Button variant="ghost" size="sm" asChild>
                <Link to="/sistem/kayit">Denetim kaydı</Link>
              </Button>
            }
          >
            <EventList events={events} />
          </Section>
        </div>
      </div>
      {reviewing && <ReviewProfessional p={reviewing} onClose={() => setReviewing(null)} />}
    </Page>
  );
}
