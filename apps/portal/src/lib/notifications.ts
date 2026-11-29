// Where a notification leads (docs/adr/9000 §13): its dossier in the place it was sent to, else the page it is about.
import type { NotificationView } from '@/api/types';

export function notificationPath(n: NotificationView): string {
  if (n.dossierId) return n.tenantSlug ? `/kurum/${n.tenantSlug}/dosya/${n.dossierId}` : `/mesleki/dosya/${n.dossierId}`;
  if (n.kind === 'professional.registered') return '/sistem/meslek-mensuplari';
  if (n.kind.startsWith('professional.')) return '/mesleki/profil';
  return '/bildirimler';
}
