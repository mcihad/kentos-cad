// The addresses the server sends (e-mail, SMS, the notification stream: crates/server/application/src/
// notification_delivery.rs) and the ones the portal builds must be pages of the portal; a renamed route would leave
// every link already sent pointing nowhere.
import { describe, expect, it } from 'vitest';
import type { NotificationView } from '@/api/types';
import tree from '../routeTree.gen.ts?raw';
import { notificationPath } from './notifications';

const paths = new Set([...tree.matchAll(/fullPath: '([^']+)'/g)].map((m) => m[1]));

describe('links', () => {
  it('keeps the pages the server links to', () => {
    for (const p of ['/kurum/$slug/dosya/$id', '/mesleki/dosya/$id', '/bildirimler', '/hesabim', '/giris', '/kayit']) expect(paths, p).toContain(p);
  });

  it('opens a notification where it leads', () => {
    const n = (o: Partial<NotificationView>): NotificationView => ({ id: 'n', at: '', kind: 'dossier.sent', title: '', body: '', read: false, dossierId: null, tenantSlug: null, ...o });
    expect(notificationPath(n({ dossierId: 'd1', tenantSlug: 'ornek' }))).toBe('/kurum/ornek/dosya/d1');
    expect(notificationPath(n({ dossierId: 'd1' }))).toBe('/mesleki/dosya/d1');
    expect(notificationPath(n({ kind: 'professional.registered' }))).toBe('/sistem/meslek-mensuplari');
    expect(notificationPath(n({ kind: 'professional.verified' }))).toBe('/mesleki/profil');
    expect(notificationPath(n({ kind: 'other' }))).toBe('/bildirimler');
  });
});
