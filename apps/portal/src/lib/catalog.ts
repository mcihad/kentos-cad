// The names the server's catalog gives codes (docs/adr/9000 §8): a status and the tone it is shown in, a profession
// and its chamber, the kinds of dossier and of document. Without the catalog a code shows as it is.
import type { DossierDirection, KindOption, PortalCatalog, Profession, ProfessionalStatus } from '@/api/types';

/** How a state is shown: the catalog's tones. */
export type Tone = 'neutral' | 'info' | 'warning' | 'success' | 'danger';

export function toneOf(text: string | undefined): Tone {
  return text === 'info' || text === 'warning' || text === 'success' || text === 'danger' ? text : 'neutral';
}

export function statusTone(c: PortalCatalog | undefined, code: string): Tone {
  return toneOf(c?.statuses.find((s) => s.code === code)?.tone);
}

export function professionalStatus(c: PortalCatalog | undefined, code: ProfessionalStatus): { label: string; tone: Tone } {
  const s = c?.professionalStatuses.find((p) => p.code === code);
  return { label: s?.label ?? code, tone: toneOf(s?.tone) };
}

export function professionLabel(c: PortalCatalog | undefined, code: Profession | null | undefined): string {
  if (!code) return '';
  return c?.professions.find((p) => p.code === code)?.label ?? code;
}

export function chamberOf(c: PortalCatalog | undefined, code: Profession): string {
  return c?.professions.find((p) => p.code === code)?.chamber ?? '';
}

export function kindsOf(c: PortalCatalog | undefined, direction: DossierDirection): KindOption[] {
  return (direction === 'application' ? c?.applicationKinds : c?.transferKinds) ?? [];
}

export function kindLabel(c: PortalCatalog | undefined, direction: DossierDirection, code: string): string {
  return kindsOf(c, direction).find((k) => k.code === code)?.label ?? code;
}

export function docTypeLabel(c: PortalCatalog | undefined, code: string): string {
  return c?.docTypes.find((d) => d.code === code)?.label ?? code;
}

const ROLES: Record<string, string> = {
  owner: 'Sahip',
  admin: 'Yönetici',
  project_manager: 'Proje yöneticisi',
  editor: 'Düzenleyici',
  viewer: 'Görüntüleyici',
};

/** A tenant role's name. */
export function roleLabel(role: string): string {
  return ROLES[role] ?? role;
}

export const ROLE_OPTIONS = Object.entries(ROLES).map(([value, label]) => ({ value, label }));

/** A role's rank: what it may do includes what the ones below may. */
export const ROLE_RANK: Record<string, number> = { viewer: 1, editor: 2, project_manager: 3, admin: 4, owner: 5 };

export function categoryLabel(category: string): string {
  return ({ municipality: 'Belediye', office: 'Büro', other: 'Kurum' } as Record<string, string>)[category] ?? category;
}

export const CATEGORY_OPTIONS = [
  { value: 'municipality', label: 'Belediye' },
  { value: 'office', label: 'Büro' },
  { value: 'other', label: 'Diğer kurum' },
];
