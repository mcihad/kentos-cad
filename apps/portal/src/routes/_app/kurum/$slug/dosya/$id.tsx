// A dossier on an organisation's side (docs/adr/9000 §5, §18): a municipality's, or an office's on its professional's
// behalf.
import { createFileRoute } from '@tanstack/react-router';
import { dossierQuery } from '@/api/queries';
import { DossierPage } from '@/features/dossier/dossier-page';
import { dossierSearch, listOf } from '@/features/dossier/search';

export const Route = createFileRoute('/_app/kurum/$slug/dosya/$id')({
  validateSearch: dossierSearch,
  loader: async ({ context, params }) => {
    const d = await context.queryClient.ensureQueryData(dossierQuery(params.id));
    const list = listOf(context.org.category === 'office' ? 'office' : 'municipality', d.summary.direction, params.slug);
    return { crumbs: [{ label: list.label, to: list.href }, { label: d.summary.number ?? 'Taslak' }], section: d.summary.direction };
  },
  component: OrgDossier,
});

function OrgDossier() {
  const { id, slug } = Route.useParams();
  const { sekme } = Route.useSearch();
  const { org } = Route.useRouteContext();
  return <DossierPage reader={org.category === 'office' ? 'office' : 'municipality'} id={id} slug={slug} tab={sekme} />;
}
