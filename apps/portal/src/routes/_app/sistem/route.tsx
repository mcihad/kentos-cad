// The platform's administration (docs/adr/9000 §6): open to its administrators only.
import { Outlet, createFileRoute } from '@tanstack/react-router';
import { AccessError } from '@/lib/errors';

export const Route = createFileRoute('/_app/sistem')({
  beforeLoad: ({ context }) => {
    if (!context.me.platformAdmin) throw new AccessError('Yetkiniz yok', 'Bu sayfa yalnız sistem yöneticilerine açık.');
  },
  staticData: { crumb: 'Sistem yönetimi' },
  component: Outlet,
});
