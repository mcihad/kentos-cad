// A professional's applications (docs/adr/9000 §5): the ones sent to municipalities and the drafts.
import { Link, createFileRoute } from '@tanstack/react-router';
import { Inbox, Plus } from 'lucide-react';
import { useQuery } from '@tanstack/react-query';
import { proDossiersQuery } from '@/api/queries';
import { professional } from '@/api/portal';
import { ListEmpty } from '@/components/list-empty';
import { Button } from '@/components/ui/button';
import { DossierListPage } from '@/features/dossiers/dossier-list-page';
import { listSearch } from '@/features/dossiers/list-search';

export const Route = createFileRoute('/_app/mesleki/basvurular/')({
  validateSearch: listSearch,
  component: ProApplications,
});

function ProApplications() {
  const search = Route.useSearch();
  const awaiting = useQuery(proDossiersQuery({ direction: 'application', awaiting: true, limit: 1 })).data?.total;
  const action = (
    <Button asChild>
      <Link to="/mesleki/basvurular/yeni">
        <Plus /> Yeni başvuru
      </Link>
    </Button>
  );
  return (
    <DossierListPage
      title="Başvurularım"
      description="Belediyelere gönderdiğiniz başvurular ve taslaklarınız: sıranın kimde olduğu, belediyenin ne istediği."
      actions={action}
      reader="professional"
      direction="application"
      search={search}
      fallback="acik"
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
      searchPlaceholder="Başlık, dosya no, belediye, parsel…"
      empty={
        <ListEmpty
          icon={Inbox}
          title="Başvuru yok"
          description="Bir belediyeye ilk başvurunuzu buradan gönderin."
          action={
            <Button asChild size="sm">
              <Link to="/mesleki/basvurular/yeni">
                <Plus /> Yeni başvuru
              </Link>
            </Button>
          }
        />
      }
    />
  );
}
