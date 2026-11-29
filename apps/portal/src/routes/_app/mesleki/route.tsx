// A professional's own practice (docs/adr/9000 §5): their applications, the work municipalities sent them, their
// projects and profile.
import { Outlet, createFileRoute } from '@tanstack/react-router';
import { AccessError } from '@/lib/errors';

export const Route = createFileRoute('/_app/mesleki')({
  beforeLoad: ({ context }) => {
    if (!context.me.professional) throw new AccessError('Meslek mensubu değilsiniz', 'Hesabınız bir meslek mensubunun değil.');
  },
  staticData: { crumb: 'Mesleki çalışma' },
  component: Outlet,
});
