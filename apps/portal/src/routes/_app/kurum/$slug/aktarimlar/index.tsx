// A municipality's transfers (docs/adr/9000 §5): the work it sent professionals, to send the project and the documents
// and to review what is delivered.
import { useQuery } from '@tanstack/react-query';
import { Link, createFileRoute } from '@tanstack/react-router';
import { Plus, Send } from 'lucide-react';
import { orgDossiersQuery } from '@/api/queries';
import { organization } from '@/api/portal';
import { ListEmpty } from '@/components/list-empty';
import { Button } from '@/components/ui/button';
import { DossierListPage } from '@/features/dossiers/dossier-list-page';
import { listSearch } from '@/features/dossiers/list-search';
import { isOrgManager } from '@/lib/contexts';

export const Route = createFileRoute('/_app/kurum/$slug/aktarimlar/')({
  validateSearch: listSearch,
  component: OrgTransfers,
});

function OrgTransfers() {
  const { org } = Route.useRouteContext();
  const search = Route.useSearch();
  const tenant = org.tenantId;
  const manager = isOrgManager(org);
  const awaiting = useQuery(orgDossiersQuery(tenant, { direction: 'transfer', awaiting: true, limit: 1 })).data?.total;
  const create = manager && (
    <Button asChild>
      <Link to="/kurum/$slug/aktarimlar/yeni" params={{ slug: org.tenantSlug }}>
        <Plus /> Yeni aktarım
      </Link>
    </Button>
  );
  return (
    <DossierListPage
      title="Proje aktarımları"
      description="Meslek mensuplarına aktardığınız işler: projeyi ve belgeleri gönderin, teslim edileni inceleyin."
      actions={create}
      reader="municipality"
      direction="transfer"
      search={search}
      fallback="sira"
      tabs={[
        { key: 'sira', label: 'Sıra bizde', count: awaiting },
        { key: 'acik', label: 'Açık' },
        { key: 'kapanan', label: 'Kapanan' },
        { key: 'tumu', label: 'Tümü' },
        { key: 'arsiv', label: 'Arşiv' },
      ]}
      queryKey={['org', tenant, 'dossiers']}
      fetch={(ask) => organization.dossiers(tenant, ask)}
      linkOf={(d) => `/kurum/${org.tenantSlug}/dosya/${d.id}`}
      mineToggle
      searchPlaceholder="Başlık, dosya no, meslek mensubu…"
      empty={
        <ListEmpty
          icon={Send}
          title="Aktarım yok"
          description={manager ? 'Bir meslek mensubuna proje aktarmak için “Yeni aktarım” ile başlayın.' : 'Kurumunuzun aktardığı işler burada görünür.'}
          action={create || undefined}
        />
      }
    />
  );
}
