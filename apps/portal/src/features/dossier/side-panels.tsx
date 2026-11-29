// A dossier's side of its page (docs/adr/9000 §5, §18, §24): whose turn it is and the legal deadline, the live project
// a transfer is done in, the documents its kind is usually sent with, the office it is shared with, its particulars
// and the other side.
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { AlarmClock, Box, Building2, Check, ExternalLink, Link2, Link2Off, Mail, Phone, Users, X } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { projectsQuery } from '@/api/queries';
import { dossier as api } from '@/api/portal';
import type { DossierDetail } from '@/api/types';
import { Fact } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { useCatalog, useMe } from '@/hooks/use-session';
import { chamberOf, professionLabel, professionalStatus } from '@/lib/catalog';
import { myOffices } from '@/lib/contexts';
import { messageOf } from '@/lib/errors';
import { day, daysLeft, initials, moment } from '@/lib/format';
import { cn } from '@/lib/utils';
import { DossierStatus } from '@/features/dossiers/shared';
import { useDossierChanged } from './use-dossier';

const CLOSED = ['approved', 'rejected', 'withdrawn', 'completed', 'declined', 'cancelled'];

function waiting(d: DossierDetail): string {
  if (CLOSED.includes(d.summary.status)) return 'Dosya kapandı.';
  if (d.summary.awaitingMe) return d.side === 'municipality' ? 'Sıra belediyenizde.' : 'Sıra sizde.';
  return d.side === 'municipality' ? 'Sıra meslek mensubunda.' : 'Sıra belediyede.';
}

function SideCard({ title, description, action, children, className }: { title: string; description?: string; action?: React.ReactNode; children: React.ReactNode; className?: string }) {
  return (
    <Card className={cn('gap-4 py-5', className)}>
      <CardHeader className="px-5">
        <CardTitle className="text-sm">{title}</CardTitle>
        {description && <CardDescription>{description}</CardDescription>}
        {action && <CardAction>{action}</CardAction>}
      </CardHeader>
      <CardContent className="px-5">{children}</CardContent>
    </Card>
  );
}

export function StatusCard({ dossier }: { dossier: DossierDetail }) {
  const s = dossier.summary;
  const c = s.clock;
  const tone = c ? (c.daysLeft < 0 ? 'danger' : c.daysLeft <= 3 ? 'warning' : 'info') : null;
  return (
    <SideCard title="Durum">
      <div className="flex flex-col gap-4">
        <div className="flex flex-wrap items-center gap-2">
          <DossierStatus status={s.status} label={s.statusLabel} />
          <span className={cn('text-sm', !s.awaitingMe && 'text-muted-foreground')}>{waiting(dossier)}</span>
        </div>
        {c && (
          <div
            className={cn(
              'rounded-lg border p-4',
              tone === 'danger' && 'border-destructive/30 bg-destructive/5',
              tone === 'warning' && 'border-warning/30 bg-warning/5',
              tone === 'info' && 'border-info/25 bg-info/5',
            )}
          >
            <div className="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
              <AlarmClock className="size-3.5" />
              {c.label}: {day(c.dueOn)}
            </div>
            <div
              className={cn(
                'tabular mt-1 text-2xl font-semibold tracking-tight',
                tone === 'danger' && 'text-destructive',
                tone === 'warning' && 'text-warning-foreground',
                tone === 'info' && 'text-info-foreground',
              )}
            >
              {daysLeft(c.daysLeft)}
            </div>
            <p className="text-muted-foreground mt-1 text-xs">{c.basis}</p>
          </div>
        )}
        {s.dueOn && s.direction === 'transfer' && (
          <dl>
            <Fact label="İstenen teslim">{day(s.dueOn)}</Fact>
          </dl>
        )}
      </div>
    </SideCard>
  );
}

/** The transfer's live project (docs/adr/9000 §24): linked by the municipality's managers; edited by the professional
 *  as a guest once they take the job on, until it closes. */
export function LiveProjectCard({ dossier }: { dossier: DossierDetail }) {
  const live = dossier.liveProject;
  const changed = useDossierChanged(dossier.summary.id);
  const projects = useQuery({ ...projectsQuery('organization', dossier.organization.tenantId), enabled: dossier.canLinkLiveProject });
  const [picked, setPicked] = useState(live?.projectId ?? '');
  const [busy, setBusy] = useState(false);
  if (!live && !dossier.canLinkLiveProject) return null;
  const say = async (projectId: string | null) => {
    setBusy(true);
    try {
      await api.setLiveProject(dossier.summary.id, projectId);
      toast.success(projectId ? 'İş canlı projeye bağlandı.' : 'Canlı proje bağlantısı kaldırıldı.');
      await changed();
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setBusy(false);
    }
  };
  const canOpen = live && (dossier.side === 'municipality' || live.granted);
  return (
    <SideCard title="Canlı proje">
      <div className="flex flex-col gap-3">
        {live && (
          <div className="flex items-center gap-3">
            <span className="bg-primary/10 text-primary flex size-9 shrink-0 items-center justify-center rounded-lg">
              <Box className="size-4" />
            </span>
            <div className="grid min-w-0 flex-1 leading-tight">
              <span className="truncate text-sm font-medium">{live.name}</span>
              <span className="text-muted-foreground text-xs">
                {dossier.side === 'professional'
                  ? live.granted
                    ? 'Misafir düzenleyicisiniz; iş kapanınca erişim kalkar.'
                    : 'İşi üstlendiğinizde misafir düzenleyici olursunuz.'
                  : live.granted
                    ? 'Meslek mensubu düzenleyici olarak çalışıyor.'
                    : 'Meslek mensubu işi üstlenince düzenleyici olur.'}
              </span>
            </div>
            {canOpen && (
              <Button variant="ghost" size="icon" asChild aria-label="Projeyi aç">
                <Link to="/proje/$tenant/$project" params={{ tenant: live.tenantId, project: live.projectId }}>
                  <ExternalLink />
                </Link>
              </Button>
            )}
          </div>
        )}
        {dossier.canLinkLiveProject && (
          <>
            <p className="text-muted-foreground text-xs">
              Kopya göndermek yerine meslek mensubu kurumun bulut projesinde misafir düzenleyici olarak çalışsın; teslim projenin kendisidir.
            </p>
            <Select value={picked || undefined} onValueChange={setPicked}>
              <SelectTrigger className="w-full" aria-label="Canlı proje">
                <SelectValue placeholder={projects.isPending ? 'Projeler yükleniyor…' : 'Proje seçin'} />
              </SelectTrigger>
              <SelectContent>
                {(projects.data?.projects ?? []).map((p) => (
                  <SelectItem key={p.id} value={p.id}>
                    {p.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <div className="flex gap-2">
              <Button size="sm" disabled={busy || !picked || picked === live?.projectId} onClick={() => void say(picked)}>
                {busy ? <Spinner /> : <Link2 />} {live ? 'Değiştir' : 'Bağla'}
              </Button>
              {live && (
                <Button size="sm" variant="ghost" disabled={busy} onClick={() => void say(null)}>
                  <Link2Off /> Bağlantıyı kaldır
                </Button>
              )}
            </div>
          </>
        )}
      </div>
    </SideCard>
  );
}

export function ChecklistCard({ dossier }: { dossier: DossierDetail }) {
  const c = dossier.checklist;
  if (!c) return null;
  const missing = c.items.filter((i) => !i.present).length;
  return (
    <SideCard
      title="Belge listesi"
      action={<span className={cn('text-xs font-medium', missing ? 'text-warning-foreground' : 'text-success-foreground')}>{missing ? `${missing} belge yok` : 'Hepsi var'}</span>}
    >
      <ul className="flex flex-col gap-2">
        {c.items.map((i) => (
          <li key={i.docType} className="flex items-center gap-2.5 text-sm">
            <span
              className={cn(
                'flex size-5 shrink-0 items-center justify-center rounded-full',
                i.present ? 'bg-success text-white' : 'bg-muted text-muted-foreground border',
              )}
            >
              {i.present ? <Check className="size-3" /> : <X className="size-3" />}
            </span>
            <span className={cn(!i.present && 'text-muted-foreground')}>
              {i.label}
              {!i.present && <span className="sr-only"> (yok)</span>}
            </span>
          </li>
        ))}
      </ul>
      <p className="text-muted-foreground mt-3 text-xs">{c.basis}</p>
    </SideCard>
  );
}

/** The office the dossier is shared with (docs/adr/9000 §18), and for its professional the way to share or take back. */
export function OfficeCard({ dossier }: { dossier: DossierDetail }) {
  const me = useMe();
  const s = dossier.summary;
  const offices = myOffices(me);
  const changed = useDossierChanged(s.id);
  const [picked, setPicked] = useState(offices[0]?.tenantId ?? '');
  const [busy, setBusy] = useState(false);
  if (!s.officeName && !(dossier.canShareWithOffice && offices.length)) return null;
  const say = async (officeId: string | null) => {
    setBusy(true);
    try {
      await api.setOffice(s.id, officeId);
      toast.success(officeId ? 'Dosya büroyla paylaşıldı.' : 'Büro paylaşımı kaldırıldı.');
      await changed();
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <SideCard title="Büro">
      {s.officeName ? (
        <div className="flex flex-col gap-3">
          <div className="flex items-center gap-3">
            <span className="bg-muted text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg">
              <Building2 className="size-4" />
            </span>
            <div className="grid leading-tight">
              <span className="text-sm font-medium">{s.officeName}</span>
              <span className="text-muted-foreground text-xs">{s.professionalName} adına; büronun meslektaşları da çalışır</span>
            </div>
          </div>
          {dossier.canShareWithOffice && (
            <Button size="sm" variant="ghost" className="self-start" disabled={busy} onClick={() => void say(null)}>
              <X /> Paylaşımı kaldır
            </Button>
          )}
        </div>
      ) : (
        <div className="flex flex-col gap-3">
          <p className="text-muted-foreground text-xs">
            Dosyayı büronuzla paylaşın: düzenleyiciler belge hazırlar ve yazışır, proje yöneticileri gönderir; sorumlu meslek mensubu yine sizsiniz.
          </p>
          <Select value={picked} onValueChange={setPicked}>
            <SelectTrigger className="w-full" aria-label="Paylaşılacak büro">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {offices.map((o) => (
                <SelectItem key={o.tenantId} value={o.tenantId}>
                  {o.tenantName}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Button size="sm" className="self-start" disabled={busy || !picked} onClick={() => void say(picked)}>
            {busy ? <Spinner /> : <Users />} Büroyla paylaş
          </Button>
        </div>
      )}
    </SideCard>
  );
}

export function FactsCard({ dossier }: { dossier: DossierDetail }) {
  const s = dossier.summary;
  return (
    <SideCard title="Bilgiler">
      <dl className="-my-2 divide-y">
        <Fact label="Dosya no">{s.number ? <span className="tabular">{s.number}</span> : 'Gönderilince verilir'}</Fact>
        <Fact label="Tür">{s.kindLabel}</Fact>
        <Fact label="Yer">{[s.site.province, s.site.district].filter(Boolean).join(', ') || null}</Fact>
        <Fact label="Mahalle">{s.site.neighbourhood}</Fact>
        <Fact label="Ada / parsel">{s.site.block || s.site.parcel ? `${s.site.block ?? '—'} ada ${s.site.parcel ?? '—'} parsel` : null}</Fact>
        {s.site.address && <Fact label="Adres">{s.site.address}</Fact>}
        {s.direction === 'application' && <Fact label="Yapı sahibi">{dossier.ownerName}</Fact>}
        <Fact label="Sorumlu">{s.assigneeName ?? (dossier.side === 'municipality' ? 'Atanmadı' : null)}</Fact>
        <Fact label="Açıldı">{moment(s.createdAt)}</Fact>
        {s.sentAt && <Fact label="Gönderildi">{moment(s.sentAt)}</Fact>}
      </dl>
    </SideCard>
  );
}

export function PartyCard({ dossier }: { dossier: DossierDetail }) {
  const catalog = useCatalog();
  if (dossier.side === 'municipality' && dossier.professional) {
    const p = dossier.professional;
    const st = professionalStatus(catalog, p.status);
    return (
      <SideCard title="Meslek mensubu">
        <div className="flex flex-col gap-3">
          <div className="flex items-center gap-3">
            <Avatar className="size-10">
              <AvatarFallback className="bg-primary/10 text-primary font-semibold">{initials(p.displayName)}</AvatarFallback>
            </Avatar>
            <div className="grid flex-1 gap-1 leading-tight">
              <span className="font-medium">{p.displayName}</span>
              <span className="text-muted-foreground text-xs">{professionLabel(catalog, p.profession)}</span>
            </div>
            <StatusBadge tone={st.tone}>{st.label}</StatusBadge>
          </div>
          <dl className="divide-y">
            <Fact label="Oda">{chamberOf(catalog, p.profession)}</Fact>
            <Fact label="Sicil no">
              <span className="tabular">{p.chamberNo}</span>
            </Fact>
            <Fact label="Büro">{p.officeName}</Fact>
            <Fact label="Telefon">{p.phone ? <a href={`tel:${p.phone}`}>{p.phone}</a> : null}</Fact>
            <Fact label="E-posta">{p.email ? <a href={`mailto:${p.email}`}>{p.email}</a> : null}</Fact>
          </dl>
        </div>
      </SideCard>
    );
  }
  const o = dossier.organization;
  return (
    <SideCard title="Belediye">
      <div className="flex flex-col gap-3">
        <div className="flex items-center gap-3">
          <span className="bg-primary/10 text-primary flex size-10 shrink-0 items-center justify-center rounded-lg">
            <Building2 className="size-4" />
          </span>
          <div className="grid leading-tight">
            <span className="font-medium">{o.name}</span>
            <span className="text-muted-foreground text-xs">{[o.province, o.district].filter(Boolean).join(', ')}</span>
          </div>
        </div>
        <div className="flex flex-col gap-1.5 text-sm">
          {o.contactEmail && (
            <a href={`mailto:${o.contactEmail}`} className="text-muted-foreground hover:text-foreground inline-flex items-center gap-2">
              <Mail className="size-3.5" /> {o.contactEmail}
            </a>
          )}
          {o.contactPhone && (
            <a href={`tel:${o.contactPhone}`} className="text-muted-foreground hover:text-foreground inline-flex items-center gap-2">
              <Phone className="size-3.5" /> {o.contactPhone}
            </a>
          )}
        </div>
      </div>
    </SideCard>
  );
}
