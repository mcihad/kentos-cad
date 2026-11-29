// A cloud project's access as the server gives it to the caller (docs/adr/9194): the role, where it comes from and what
// it may do, in the words of the desktop's sharing window.
import type { ProjectAccessView, ProjectRole } from '@/api/types';

const ROLES: Record<ProjectRole, [string, string]> = {
  owner: ['Sahip', 'Projenin her işini yapar: paylaşır, formları tasarlar ve yayınlar, projeyi devreder ya da siler.'],
  manager: ['Yönetici', 'Düzenleyicinin yapabildikleri; ad, ayar ve katmanları değiştirir, formları tasarlar ve yayınlar, projeyi paylaşır.'],
  editor: ['Düzenleyici', 'Nesneleri çizer, değiştirir ve siler.'],
  entry: ['Veri girişi', 'Kayıtların özniteliklerini yalnız yayımlanmış formla, formun gösterdiği alanlarda düzenler; çizimi değiştiremez, indiremez.'],
  commenter: ['Yorumcu', 'Görüntüleyicinin yapabildikleri ve yorum.'],
  viewer: ['Görüntüleyici', 'Projeyi açar, görür, indirir ve geçmişine bakar; değiştiremez.'],
};

const VIA: Record<ProjectAccessView['via'], string> = {
  owner: 'Projenin sahibi',
  grant: 'Paylaşımla',
  policy: 'Kurumun kuralıyla',
};

export function roleName(role: ProjectRole): string {
  return ROLES[role][0];
}

/** Whether the caller reads and writes the records through forms alone (a Veri girişi), as the server decides it. */
export function throughForms(a: ProjectAccessView): boolean {
  return a.permissions.includes('forms.use') && !a.permissions.includes('feature.write');
}

export function AccessText({ access }: { access: ProjectAccessView }) {
  const [name, hint] = ROLES[access.role];
  return (
    <div data-slot="project-access" className="flex flex-col gap-1">
      <div className="text-sm">
        <span className="font-medium">{name}</span>
        <span className="text-muted-foreground"> · {VIA[access.via]}</span>
      </div>
      <p className="text-muted-foreground text-xs">{hint}</p>
    </div>
  );
}
