// An organisation's cloud projects (docs/adr/9000 §15) and the reader's role in each.
import { useQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { FolderOpen } from 'lucide-react';
import { projectsQuery } from '@/api/queries';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { Card } from '@/components/ui/card';
import { ProjectsTable } from '@/features/projects/projects-table';

export const Route = createFileRoute('/_app/kurum/$slug/projeler')({
  staticData: { crumb: 'Projeler' },
  component: OrgProjects,
});

function OrgProjects() {
  const { org } = Route.useRouteContext();
  const page = useQuery(projectsQuery('organization', org.tenantId));
  return (
    <Page>
      <PageHeader
        title="Projeler"
        description="Kurumun buluttaki projeleri ve her birinde rolünüz. Bir projeyi açınca çizimini, kayıtlarını, eklerini ve revizyonlarını görürsünüz; masaüstü ve mobil aynı projelere bakar."
      />
      <Card className="gap-0 overflow-hidden py-0">
        <ProjectsTable
          projects={page.data?.projects}
          isLoading={page.isPending}
          empty={<ListEmpty icon={FolderOpen} title="Bulutta proje yok" description="KentOS masaüstünden buluta kaydedilen ya da bir başvurudan açılan projeler burada görünür." />}
        />
      </Card>
    </Page>
  );
}
