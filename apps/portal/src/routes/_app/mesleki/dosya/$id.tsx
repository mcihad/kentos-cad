// A dossier on the professional's side (docs/adr/9000 §5).
import { createFileRoute } from '@tanstack/react-router';
import { dossierQuery } from '@/api/queries';
import { DossierPage } from '@/features/dossier/dossier-page';
import { dossierSearch, listOf } from '@/features/dossier/search';

export const Route = createFileRoute('/_app/mesleki/dosya/$id')({
  validateSearch: dossierSearch,
  loader: async ({ context, params }) => {
    const d = await context.queryClient.ensureQueryData(dossierQuery(params.id));
    const list = listOf('professional', d.summary.direction, undefined);
    return { crumbs: [{ label: list.label, to: list.href }, { label: d.summary.number ?? 'Taslak' }], section: d.summary.direction };
  },
  component: ProDossier,
});

function ProDossier() {
  const { id } = Route.useParams();
  const { sekme } = Route.useSearch();
  return <DossierPage reader="professional" id={id} tab={sekme} />;
}
