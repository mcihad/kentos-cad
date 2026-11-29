// Where a person works on the portal (docs/adr/9000 §8): the platform's administration, one of their organisations
// (a municipality or an office), or their own practice as a professional. Every page belongs to one of them.
import type { PortalMe, PortalMembership } from '@/api/types';
import { ROLE_RANK } from './catalog';

export type WorkContext = { kind: 'admin' } | { kind: 'org'; org: PortalMembership } | { kind: 'pro' };

/** Every place the person may work in, in the order the switcher lists them. */
export function contextsOf(me: PortalMe): WorkContext[] {
  const out: WorkContext[] = [];
  if (me.platformAdmin) out.push({ kind: 'admin' });
  for (const org of me.organizations) out.push({ kind: 'org', org });
  if (me.professional) out.push({ kind: 'pro' });
  return out;
}

/** A context's identity, for comparing and keying. */
export function contextKey(c: WorkContext): string {
  return c.kind === 'org' ? `org:${c.org.tenantId}` : c.kind;
}

/** The address a context opens at. */
export function homePath(c: WorkContext): string {
  switch (c.kind) {
    case 'admin':
      return '/sistem';
    case 'org':
      return `/kurum/${c.org.tenantSlug}`;
    case 'pro':
      return '/mesleki';
  }
}

/** The context an address belongs to, when it names one. */
export function contextOfPath(me: PortalMe, path: string): WorkContext | null {
  const [, first, second] = path.split('?')[0].split('/');
  if (first === 'sistem' && me.platformAdmin) return { kind: 'admin' };
  if (first === 'kurum') {
    const org = me.organizations.find((o) => o.tenantSlug === second);
    return org ? { kind: 'org', org } : null;
  }
  if (first === 'mesleki' && me.professional) return { kind: 'pro' };
  if (first === 'proje') {
    const org = me.organizations.find((o) => o.tenantId === second);
    if (org) return { kind: 'org', org };
    if (me.professional) return { kind: 'pro' };
  }
  return null;
}

export function isOrgAdmin(org: PortalMembership): boolean {
  return org.role === 'owner' || org.role === 'admin';
}

/** The offices the person may share a dossier with or apply for (docs/adr/9000 §18): an editor and above, usable. */
export function myOffices(me: PortalMe): PortalMembership[] {
  return me.organizations.filter((o) => o.category === 'office' && o.usable && (ROLE_RANK[o.role] ?? 0) >= 2);
}

/** Who may open and send an organisation's transfers (docs/adr/9000 §5): its project managers and above. */
export function isOrgManager(org: PortalMembership): boolean {
  return (ROLE_RANK[org.role] ?? 0) >= 3;
}
