// Each place's pages in the sidebar (docs/adr/9000 §8): what the person can open there, and what waits for them
// (waiting dossiers, professionals to check) beside it.
import { type LinkOptions, linkOptions } from '@tanstack/react-router';
import {
  BadgeCheck,
  Building2,
  ChartColumn,
  FolderOpen,
  Inbox,
  LayoutDashboard,
  type LucideIcon,
  Receipt,
  ScrollText,
  Send,
  Settings,
  UserRound,
  Users,
} from 'lucide-react';
import type { DossierDashboard } from '@/api/types';
import { isOrgAdmin, type WorkContext } from './contexts';

export type NavItem = {
  label: string;
  icon: LucideIcon;
  link: LinkOptions;
  /** Whether the current address belongs to the item. */
  active: (path: string) => boolean;
  count?: number;
  /** A dossier's page is the item of its direction (its loader says it: `section`). */
  section?: 'application' | 'transfer';
};

export type NavGroup = { label: string; items: NavItem[] };

/** How many of a summary's dossiers go one way and stand in one of the statuses. */
export function countOf(s: DossierDashboard | undefined, direction: string, statuses: string[]): number {
  return (s?.counts ?? []).filter((x) => x.direction === direction && statuses.includes(x.status)).reduce((n, x) => n + x.count, 0);
}

export type NavCounts = { professionals?: number; applications?: number; transfers?: number };

export function navOf(c: WorkContext, counts: NavCounts): NavGroup[] {
  switch (c.kind) {
    case 'admin':
      return [
        {
          label: 'Sistem yönetimi',
          items: [
            { label: 'Genel bakış', icon: LayoutDashboard, link: linkOptions({ to: '/sistem' }), active: (p) => p === '/sistem' },
            { label: 'Kurumlar', icon: Building2, link: linkOptions({ to: '/sistem/kurumlar' }), active: (p) => p.startsWith('/sistem/kurumlar') },
            {
              label: 'Meslek mensupları',
              icon: BadgeCheck,
              link: linkOptions({ to: '/sistem/meslek-mensuplari' }),
              active: (p) => p.startsWith('/sistem/meslek-mensuplari'),
              count: counts.professionals,
            },
            { label: 'Hesaplar', icon: Users, link: linkOptions({ to: '/sistem/hesaplar' }), active: (p) => p.startsWith('/sistem/hesaplar') },
            { label: 'Denetim kaydı', icon: ScrollText, link: linkOptions({ to: '/sistem/kayit' }), active: (p) => p.startsWith('/sistem/kayit') },
            { label: 'Platform ayarları', icon: Settings, link: linkOptions({ to: '/sistem/ayarlar' }), active: (p) => p.startsWith('/sistem/ayarlar') },
          ],
        },
      ];
    case 'org': {
      const slug = c.org.tenantSlug;
      const base = `/kurum/${slug}`;
      const params = { slug };
      const work: NavItem[] = [
        { label: 'Genel bakış', icon: LayoutDashboard, link: linkOptions({ to: '/kurum/$slug', params }), active: (p) => p === base },
      ];
      if (c.org.category === 'municipality') {
        work.push(
          {
            label: 'Gelen başvurular',
            icon: Inbox,
            link: linkOptions({ to: '/kurum/$slug/basvurular', params }),
            active: (p) => p.startsWith(`${base}/basvurular`),
            count: counts.applications,
            section: 'application',
          },
          {
            label: 'Proje aktarımları',
            icon: Send,
            link: linkOptions({ to: '/kurum/$slug/aktarimlar', params }),
            active: (p) => p.startsWith(`${base}/aktarimlar`),
            count: counts.transfers,
            section: 'transfer',
          },
          {
            label: 'Meslek mensupları',
            icon: BadgeCheck,
            link: linkOptions({ to: '/kurum/$slug/meslek-mensuplari', params }),
            active: (p) => p.startsWith(`${base}/meslek-mensuplari`),
          },
          { label: 'Harç ve ücretler', icon: Receipt, link: linkOptions({ to: '/kurum/$slug/harclar', params }), active: (p) => p.startsWith(`${base}/harclar`) },
          { label: 'İstatistikler', icon: ChartColumn, link: linkOptions({ to: '/kurum/$slug/istatistik', params }), active: (p) => p.startsWith(`${base}/istatistik`) },
        );
      } else {
        work.push(
          {
            label: 'Başvurular',
            icon: Inbox,
            link: linkOptions({ to: '/kurum/$slug/basvurular', params }),
            active: (p) => p.startsWith(`${base}/basvurular`),
            section: 'application',
          },
          {
            label: 'Aktarılan işler',
            icon: Send,
            link: linkOptions({ to: '/kurum/$slug/isler', params }),
            active: (p) => p.startsWith(`${base}/isler`),
            section: 'transfer',
          },
        );
      }
      work.push({
        label: 'Projeler',
        icon: FolderOpen,
        link: linkOptions({ to: '/kurum/$slug/projeler', params }),
        active: (p) => p.startsWith(`${base}/projeler`) || p.startsWith(`/proje/${c.org.tenantId}`),
      });
      const groups: NavGroup[] = [{ label: c.org.category === 'municipality' ? 'Belediye' : 'Büro', items: work }];
      if (isOrgAdmin(c.org)) {
        groups.push({
          label: 'Yönetim',
          items: [
            { label: 'Üyeler', icon: Users, link: linkOptions({ to: '/kurum/$slug/uyeler', params }), active: (p) => p.startsWith(`${base}/uyeler`) },
            { label: 'Kurum ayarları', icon: Settings, link: linkOptions({ to: '/kurum/$slug/ayarlar', params }), active: (p) => p.startsWith(`${base}/ayarlar`) },
          ],
        });
      }
      return groups;
    }
    case 'pro':
      return [
        {
          label: 'Mesleki çalışma',
          items: [
            { label: 'Genel bakış', icon: LayoutDashboard, link: linkOptions({ to: '/mesleki' }), active: (p) => p === '/mesleki' },
            {
              label: 'Başvurularım',
              icon: Inbox,
              link: linkOptions({ to: '/mesleki/basvurular' }),
              active: (p) => p.startsWith('/mesleki/basvurular'),
              count: counts.applications,
              section: 'application',
            },
            {
              label: 'Aktarılan işler',
              icon: Send,
              link: linkOptions({ to: '/mesleki/isler' }),
              active: (p) => p.startsWith('/mesleki/isler'),
              count: counts.transfers,
              section: 'transfer',
            },
            { label: 'Projelerim', icon: FolderOpen, link: linkOptions({ to: '/mesleki/projeler' }), active: (p) => p.startsWith('/mesleki/projeler') || p.startsWith('/proje/') },
            { label: 'Profil', icon: UserRound, link: linkOptions({ to: '/mesleki/profil' }), active: (p) => p.startsWith('/mesleki/profil') },
          ],
        },
      ];
  }
}
