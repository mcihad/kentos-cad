// A municipality's transfers to professionals: the list and a new one. An office has none of its own; the work
// municipalities send its professionals is under "Aktarılan işler".
import { Outlet, createFileRoute } from '@tanstack/react-router';
import { AccessError } from '@/lib/errors';

export const Route = createFileRoute('/_app/kurum/$slug/aktarimlar')({
  beforeLoad: ({ context }) => {
    if (context.org.category !== 'municipality') throw new AccessError('Sayfa bulunamadı', 'Proje aktarımı belediyelerin işidir; büronun aktarılan işleri “Aktarılan işler” sayfasında.');
  },
  staticData: { crumb: 'Proje aktarımları' },
  component: Outlet,
});
