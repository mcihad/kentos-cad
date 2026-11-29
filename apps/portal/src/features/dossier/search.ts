// A dossier page's address (docs/adr/9000 §5): its tab; who reads it; the list it belongs to. Apart from the page's
// components, so the route's search and loader do not load the page (docs/adr/9005).
import { z } from 'zod';

export const dossierSearch = z.object({
  sekme: z.enum(['paket', 'yazisma', 'harc', 'gecmis']).optional().catch(undefined),
});

export type DossierTab = z.infer<typeof dossierSearch>['sekme'];

export type Reader = 'municipality' | 'office' | 'professional';

/** The list a dossier belongs to, as its reader names it. */
export function listOf(reader: Reader, direction: 'application' | 'transfer', slug?: string): { label: string; href: string } {
  const application = direction === 'application';
  const base = reader === 'professional' ? '/mesleki' : `/kurum/${slug}`;
  const href = reader === 'municipality' ? `${base}/${application ? 'basvurular' : 'aktarimlar'}` : `${base}/${application ? 'basvurular' : 'isler'}`;
  const label =
    reader === 'municipality'
      ? application
        ? 'Gelen başvurular'
        : 'Proje aktarımları'
      : reader === 'office'
        ? application
          ? 'Büronun başvuruları'
          : 'Aktarılan işler'
        : application
          ? 'Başvurularım'
          : 'Aktarılan işler';
  return { label, href };
}
