// An office's transferred work (docs/adr/9000 §18): what municipalities sent its professionals and they share with the
// office.
import { useQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Send } from 'lucide-react';
import { orgDossiersQuery } from '@/api/queries';
import { organization } from '@/api/portal';
import { ListEmpty } from '@/components/list-empty';
import { DossierListPage } from '@/features/dossiers/dossier-list-page';
import { listSearch } from '@/features/dossiers/list-search';
import { AccessError } from '@/lib/errors';

export const Route = createFileRoute('/_app/kurum/$slug/isler')({
  validateSearch: listSearch,
  beforeLoad: ({ context }) => {
    if (context.org.category !== 'office') throw new AccessError('Sayfa bulunamadı', 'Bu sayfa bürolar içindir; belediyenin aktarımları “Proje aktarımları” sayfasında.');
  },
  staticData: { crumb: 'Aktarılan işler' },
  component: OfficeWork,
});

function OfficeWork() {
  const { org } = Route.useRouteContext();
  const search = Route.useSearch();
  const tenant = org.tenantId;
  const awaiting = useQuery(orgDossiersQuery(tenant, { direction: 'transfer', awaiting: true, limit: 1 })).data?.total;
  return (
    <DossierListPage
      title="Aktarılan işler"
      description="Belediyelerin büronun meslek mensuplarına aktardığı ve büroyla paylaşılan işler."
      reader="professional"
      direction="transfer"
      search={search}
      fallback="sira"
      tabs={[
        { key: 'sira', label: 'Sıra büroda', count: awaiting },
        { key: 'acik', label: 'Açık' },
        { key: 'kapanan', label: 'Kapanan' },
        { key: 'tumu', label: 'Tümü' },
      ]}
      queryKey={['org', tenant, 'dossiers']}
      fetch={(ask) => organization.dossiers(tenant, ask)}
      linkOf={(d) => `/kurum/${org.tenantSlug}/dosya/${d.id}`}
      searchPlaceholder="Başlık, dosya no, belediye, parsel…"
      empty={<ListEmpty icon={Send} title="İş yok" description="Belediyeler büronun meslek mensuplarına iş aktardıkça ve dosyalar büroyla paylaşıldıkça burada görünür." />}
    />
  );
}
