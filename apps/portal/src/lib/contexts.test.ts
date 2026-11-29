// Where a person works (docs/adr/9000 §8, §18): the places their account opens, the one an address names, who may
// transfer work, the offices they may apply for.
import { describe, expect, it } from 'vitest';
import type { PortalMe, PortalMembership } from '@/api/types';
import { contextOfPath, contextsOf, homePath, isOrgAdmin, isOrgManager, myOffices } from './contexts';

const org = (o: Partial<PortalMembership>): PortalMembership => ({
  tenantId: 't1',
  tenantSlug: 'ornek',
  tenantName: 'Örnek Belediyesi',
  category: 'municipality',
  role: 'editor',
  usable: true,
  province: 'Sivas',
  district: 'Merkez',
  ...o,
});

const me = (m: Partial<PortalMe>): PortalMe =>
  ({ user: { id: 'u1', displayName: 'Ayşe Yılmaz', method: 'local' }, login: 'ayse', platformAdmin: false, professional: null, organizations: [], unread: 0, ...m }) as PortalMe;

describe('contexts', () => {
  const pro = { status: 'verified' } as PortalMe['professional'];
  const person = me({ platformAdmin: true, professional: pro, organizations: [org({}), org({ tenantId: 't2', tenantSlug: 'buro', category: 'office', role: 'owner' })] });

  it('lists the administration, the organisations, then the practice', () => {
    expect(contextsOf(person).map((c) => (c.kind === 'org' ? c.org.tenantSlug : c.kind))).toEqual(['admin', 'ornek', 'buro', 'pro']);
    expect(contextsOf(person).map(homePath)).toEqual(['/sistem', '/kurum/ornek', '/kurum/buro', '/mesleki']);
  });

  it('reads the place from the address', () => {
    expect(contextOfPath(person, '/kurum/buro/basvurular')).toMatchObject({ kind: 'org', org: { tenantSlug: 'buro' } });
    expect(contextOfPath(person, '/sistem/kurumlar')).toEqual({ kind: 'admin' });
    expect(contextOfPath(person, '/mesleki/dosya/x')).toEqual({ kind: 'pro' });
    // A project of an organisation the person is in is that organisation's; another one is their practice's.
    expect(contextOfPath(person, '/proje/t2/p1')).toMatchObject({ kind: 'org', org: { tenantId: 't2' } });
    expect(contextOfPath(person, '/proje/personal/p1')).toEqual({ kind: 'pro' });
    expect(contextOfPath(person, '/kurum/yok')).toBeNull();
    expect(contextOfPath(me({}), '/sistem')).toBeNull();
  });

  it('lets project managers and above transfer, owners and admins manage', () => {
    expect(isOrgManager(org({ role: 'editor' }))).toBe(false);
    expect(isOrgManager(org({ role: 'project_manager' }))).toBe(true);
    expect(isOrgAdmin(org({ role: 'project_manager' }))).toBe(false);
    expect(isOrgAdmin(org({ role: 'admin' }))).toBe(true);
  });

  it('offers the usable offices the person edits in', () => {
    const offices = myOffices(
      me({
        organizations: [
          org({ tenantId: 'a', category: 'office', role: 'editor' }),
          org({ tenantId: 'b', category: 'office', role: 'viewer' }),
          org({ tenantId: 'c', category: 'office', role: 'owner', usable: false }),
          org({ tenantId: 'd', category: 'municipality', role: 'owner' }),
        ],
      }),
    );
    expect(offices.map((o) => o.tenantId)).toEqual(['a']);
  });
});
