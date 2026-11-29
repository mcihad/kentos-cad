// An organisation's applications (docs/adr/9000 §5, §18). A municipality's: those professionals sent it, to review,
// to ask for corrections once, to decide. An office's: those its professionals share with it or opened on its behalf.
import { useQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Inbox } from 'lucide-react';
import { orgDossiersQuery } from '@/api/queries';
import { organization } from '@/api/portal';
import { ListEmpty } from '@/components/list-empty';
import { DossierListPage } from '@/features/dossiers/dossier-list-page';
import { listSearch } from '@/features/dossiers/list-search';

export const Route = createFileRoute('/_app/kurum/$slug/basvurular')({
  validateSearch: listSearch,
  loader: ({ context }) => ({ crumb: context.org.category === 'office' ? 'Büronun başvuruları' : 'Gelen başvurular' }),
  component: OrgApplications,
});

function OrgApplications() {
  const { org } = Route.useRouteContext();
  const search = Route.useSearch();
  const tenant = org.tenantId;
  const office = org.category === 'office';
  const awaiting = useQuery(orgDossiersQuery(tenant, { direction: 'application', awaiting: true, limit: 1 })).data?.total;
  const waiting = search.liste === undefined || search.liste === 'sira';
  return (
    <DossierListPage
      title={office ? 'Büronun başvuruları' : 'Gelen başvurular'}
      description={
        office
          ? 'Büronun meslek mensuplarının büroyla paylaştığı başvurular: belgeleri hazırlayın, yazışın; proje yöneticileri gönderir.'
          : 'Meslek mensuplarının belediyenize gönderdiği başvurular: inceleyin, eksikleri bir defada bildirin, karar verin.'
      }
      reader={office ? 'professional' : 'municipality'}
      direction="application"
      search={search}
      fallback="sira"
      tabs={[
        { key: 'sira', label: office ? 'Sıra büroda' : 'Sıra bizde', count: awaiting },
        { key: 'acik', label: 'Açık' },
        { key: 'kapanan', label: 'Kapanan' },
        { key: 'tumu', label: 'Tümü' },
        ...(office ? [] : [{ key: 'arsiv' as const, label: 'Arşiv' }]),
      ]}
      queryKey={['org', tenant, 'dossiers']}
      fetch={(ask) => organization.dossiers(tenant, ask)}
      linkOf={(d) => `/kurum/${org.tenantSlug}/dosya/${d.id}`}
      mineToggle={!office}
      searchPlaceholder={office ? 'Başlık, dosya no, belediye, parsel…' : 'Başlık, dosya no, meslek mensubu, parsel…'}
      empty={
        <ListEmpty
          icon={Inbox}
          title={waiting ? (office ? 'Sırası büroda olan başvuru yok' : 'Sırası belediyede olan başvuru yok') : 'Başvuru yok'}
          description={
            office
              ? 'Meslek mensupları başvurularını büroyla paylaştıkça ya da büro adına başvurdukça burada görünür.'
              : 'Meslek mensupları başvuru gönderdikçe burada görünür.'
          }
        />
      }
    />
  );
}
