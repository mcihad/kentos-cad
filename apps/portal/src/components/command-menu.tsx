// The command palette (Ctrl+K or /): the place's pages, the other places, a dossier by its number or title, and the
// few actions a person takes often. Ctrl+N/T/W and Alt+F/D/E stay the browser's (CLAUDE.md §3).
import { useQuery } from '@tanstack/react-query';
import { useRouter } from '@tanstack/react-router';
import { FilePlus2, FileText, LogOut, Moon, Search, Send, Sun } from 'lucide-react';
import { useDeferredValue, useEffect, useState } from 'react';
import { organization, portal, professional } from '@/api/portal';
import type { DossierSummary } from '@/api/types';
import { Button } from '@/components/ui/button';
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  CommandShortcut,
} from '@/components/ui/command';
import { Kbd } from '@/components/ui/kbd';
import { useMe, useWorkContext } from '@/hooks/use-session';
import { contextKey, contextsOf, homePath, type WorkContext } from '@/lib/contexts';
import { navOf } from '@/lib/nav';
import { useTheme } from '@/lib/theme';
import { dossierPath } from '@/lib/dossier-links';

function contextLabel(c: WorkContext, proName: string): string {
  return c.kind === 'admin' ? 'Sistem yönetimi' : c.kind === 'org' ? c.org.tenantName : proName;
}

/** The dossiers whose number or title holds the text, in the place the person works in. */
function useDossierSearch(c: WorkContext | null, text: string) {
  const q = text.trim();
  return useQuery({
    queryKey: ['search', c ? contextKey(c) : '', q],
    enabled: q.length >= 2 && c !== null && c.kind !== 'admin',
    staleTime: 10_000,
    queryFn: async (): Promise<DossierSummary[]> => {
      if (!c || c.kind === 'admin') return [];
      const list = c.kind === 'org' ? await organization.dossiers(c.org.tenantId, { q, limit: 8 }) : await professional.dossiers({ q, limit: 8 });
      return list.items;
    },
  });
}

export function CommandMenu() {
  const [open, setOpen] = useState(false);
  const [text, setText] = useState('');
  const deferred = useDeferredValue(text);
  const me = useMe();
  const current = useWorkContext();
  const router = useRouter();
  const { resolved, setChoice } = useTheme();
  const found = useDossierSearch(current, deferred);

  useEffect(() => {
    const down = (e: KeyboardEvent) => {
      const typing = e.target instanceof HTMLElement && (e.target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName));
      if ((e.key === 'k' && (e.metaKey || e.ctrlKey)) || (e.key === '/' && !typing)) {
        e.preventDefault();
        setOpen((o) => !o);
      }
    };
    document.addEventListener('keydown', down);
    return () => document.removeEventListener('keydown', down);
  }, []);

  const go = (path: string) => {
    setOpen(false);
    setText('');
    router.history.push(path);
  };
  const pages = current ? navOf(current, {}).flatMap((g) => g.items) : [];
  const others = contextsOf(me).filter((c) => !current || contextKey(c) !== contextKey(current));
  const proName = me.professional?.displayName ?? 'Mesleki çalışma';

  return (
    <>
      <Button
        variant="outline"
        className="text-muted-foreground bg-muted/40 hidden h-8 w-64 justify-start gap-2 px-2.5 font-normal shadow-none md:flex"
        onClick={() => setOpen(true)}
      >
        <Search className="size-4" />
        <span className="flex-1 text-left">Dosya ya da sayfa ara…</span>
        <Kbd>Ctrl K</Kbd>
      </Button>
      <Button variant="ghost" size="icon" className="md:hidden" aria-label="Ara" onClick={() => setOpen(true)}>
        <Search />
      </Button>
      <CommandDialog open={open} onOpenChange={setOpen} title="Komut paleti" description="Bir sayfaya, çalışma yerine ya da dosyaya gidin." className="sm:max-w-xl">
        {/* The dialog of shadcn/ui's radix-nova holds no Command of its own: without one the items have no store. */}
        <Command>
          <CommandInput placeholder="Dosya no, başlık ya da sayfa adı yazın…" value={text} onValueChange={setText} />
        <CommandList>
          <CommandEmpty>{found.isFetching ? 'Aranıyor…' : 'Sonuç yok.'}</CommandEmpty>
          {(found.data?.length ?? 0) > 0 && current && (
            <CommandGroup heading="Dosyalar">
              {found.data?.map((d) => (
                <CommandItem key={d.id} value={`${deferred} ${d.number ?? ''} ${d.title}`} onSelect={() => go(dossierPath(current, d))}>
                  <FileText />
                  <span className="text-muted-foreground tabular w-20 shrink-0 text-xs">{d.number ?? 'Taslak'}</span>
                  <span className="truncate">{d.title}</span>
                  <CommandShortcut>{d.statusLabel}</CommandShortcut>
                </CommandItem>
              ))}
            </CommandGroup>
          )}
          <CommandGroup heading="Sayfalar">
            {pages.map((p) => {
              const Icon = p.icon;
              return (
                <CommandItem
                  key={p.label}
                  value={`sayfa ${p.label}`}
                  onSelect={() => {
                    setOpen(false);
                    void router.navigate(p.link);
                  }}
                >
                  <Icon /> {p.label}
                </CommandItem>
              );
            })}
          </CommandGroup>
          {(current?.kind === 'pro' || (current?.kind === 'org' && current.org.category === 'municipality')) && (
            <CommandGroup heading="Eylemler">
              {current.kind === 'pro' && (
                <CommandItem value="yeni başvuru" onSelect={() => go('/mesleki/basvurular/yeni')}>
                  <FilePlus2 /> Yeni başvuru
                </CommandItem>
              )}
              {current.kind === 'org' && (
                <CommandItem value="yeni aktarım" onSelect={() => go(`/kurum/${current.org.tenantSlug}/aktarimlar/yeni`)}>
                  <Send /> Yeni proje aktarımı
                </CommandItem>
              )}
            </CommandGroup>
          )}
          {others.length > 0 && (
            <>
              <CommandSeparator />
              <CommandGroup heading="Çalışma yerleri">
                {others.map((c) => (
                  <CommandItem key={contextKey(c)} value={`yer ${contextLabel(c, proName)}`} onSelect={() => go(homePath(c))}>
                    {contextLabel(c, proName)}
                  </CommandItem>
                ))}
              </CommandGroup>
            </>
          )}
          <CommandSeparator />
          <CommandGroup heading="Genel">
            <CommandItem value="tema görünüm" onSelect={() => setChoice(resolved === 'dark' ? 'light' : 'dark')}>
              {resolved === 'dark' ? <Sun /> : <Moon />} {resolved === 'dark' ? 'Açık temaya geç' : 'Koyu temaya geç'}
            </CommandItem>
            <CommandItem
              value="oturumu kapat çıkış"
              onSelect={() => {
                void portal.logout().finally(() => go('/giris'));
              }}
            >
              <LogOut /> Oturumu kapat
            </CommandItem>
          </CommandGroup>
          </CommandList>
        </Command>
      </CommandDialog>
    </>
  );
}
