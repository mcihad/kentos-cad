// A professional's own cloud projects (docs/adr/9000 §7): where a transferred project they opened lands, and what they
// add to a package from.
import { useQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { FolderOpen } from 'lucide-react';
import { projectsQuery } from '@/api/queries';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { Card } from '@/components/ui/card';
import { ProjectsTable } from '@/features/projects/projects-table';

export const Route = createFileRoute('/_app/mesleki/projeler')({
  staticData: { crumb: 'Projelerim' },
  component: ProProjects,
});

function ProProjects() {
  const page = useQuery(projectsQuery('mine'));
  return (
    <Page>
      <PageHeader
        title="Projelerim"
        description="Buluttaki projeleriniz. Belediyenin aktardığı bir projeyi dosya sayfasından “Proje olarak aç” ile buraya alırsınız; teslim ederken “Projeden ekle” ile pakete koyarsınız."
      />
      <Card className="gap-0 overflow-hidden py-0">
        <ProjectsTable
          projects={page.data?.projects}
          isLoading={page.isPending}
          empty={<ListEmpty icon={FolderOpen} title="Bulutta projeniz yok" description="KentOS masaüstünden ya da web uygulamasından buluta kaydettiğiniz projeler burada görünür." />}
        />
      </Card>
    </Page>
  );
}
