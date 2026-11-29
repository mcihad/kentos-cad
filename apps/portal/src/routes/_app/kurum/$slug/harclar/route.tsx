// A municipality's fees and charges: its tariffs and one tariff.
import { Outlet, createFileRoute } from '@tanstack/react-router';
import { AccessError } from '@/lib/errors';

export const Route = createFileRoute('/_app/kurum/$slug/harclar')({
  beforeLoad: ({ context }) => {
    if (context.org.category !== 'municipality') throw new AccessError('Sayfa bulunamadı', 'Harç ve ücret tarifeleri belediyeler içindir.');
  },
  staticData: { crumb: 'Harç ve ücretler' },
  component: Outlet,
});
