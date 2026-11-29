// A dossier's page in the place the person works in: an organisation's own address, or the professional's.
import type { DossierSummary } from '@/api/types';
import type { WorkContext } from './contexts';

export function dossierPath(c: WorkContext, d: Pick<DossierSummary, 'id'>): string {
  return c.kind === 'org' ? `/kurum/${c.org.tenantSlug}/dosya/${d.id}` : `/mesleki/dosya/${d.id}`;
}
