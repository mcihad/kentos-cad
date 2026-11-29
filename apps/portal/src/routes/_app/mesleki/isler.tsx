// The work municipalities sent a professional (docs/adr/9000 §5): take it on, prepare it, deliver it.
import { useQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Send } from 'lucide-react';
import { proDossiersQuery } from '@/api/queries';
import { professional } from '@/api/portal';
import { ListEmpty } from '@/components/list-empty';
import { DossierListPage } from '@/features/dossiers/dossier-list-page';
import { listSearch } from '@/features/dossiers/list-search';

export const Route = createFileRoute('/_app/mesleki/isler')({
  validateSearch: listSearch,
  staticData: { crumb: 'Aktarılan işler' },
  component: ProTransfers,
});

function ProTransfers() {
  const search = Route.useSearch();
  const awaiting = useQuery(proDossiersQuery({ direction: 'transfer', awaiting: true, limit: 1 })).data?.total;
  return (
    <DossierListPage
      title="Aktarılan işler"
      description="Belediyelerin size aktardığı işler: üstlenin, hazırlayın, teslim edin."
      reader="professional"
      direction="transfer"
      search={search}
      fallback="sira"
      tabs={[
        { key: 'sira', label: 'Sıra sizde', count: awaiting },
        { key: 'acik', label: 'Açık' },
        { key: 'kapanan', label: 'Kapanan' },
        { key: 'tumu', label: 'Tümü' },
        { key: 'arsiv', label: 'Arşiv' },
      ]}
      queryKey={['pro', 'dossiers']}
      fetch={professional.dossiers}
      linkOf={(d) => `/mesleki/dosya/${d.id}`}
      searchPlaceholder="Başlık, dosya no, belediye…"
      empty={<ListEmpty icon={Send} title="Size aktarılan iş yok" description="Bir belediye size proje aktardığında burada görünür." />}
    />
  );
}
