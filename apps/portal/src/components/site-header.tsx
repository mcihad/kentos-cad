// The bar above every page: the sidebar's toggle, where the person is (the breadcrumbs from the routes' names), the
// palette, the bell and the theme.
import { Link, useMatches } from '@tanstack/react-router';
import { Moon, Sun } from 'lucide-react';
import { Fragment, useEffect } from 'react';
import { CommandMenu } from '@/components/command-menu';
import { NotificationsMenu } from '@/components/notifications-menu';
import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { SidebarTrigger } from '@/components/ui/sidebar';
import { useTheme } from '@/lib/theme';

type Crumb = { label: string; to: string };

/** Each route's name: its loader's `crumb`, else its static one; a route without one is no step of the path. */
function useCrumbs(): Crumb[] {
  return useMatches({
    select: (ms) =>
      ms
        .flatMap((m) => {
          const data = m.loaderData as { crumb?: string; crumbs?: { label: string; to?: string }[] } | undefined;
          // A page outside its list's route names the list too (a dossier: its list, then its number).
          if (data?.crumbs) return data.crumbs.map((c) => ({ label: c.label, to: c.to ?? m.pathname }));
          const label = data?.crumb ?? m.staticData?.crumb;
          return label ? [{ label, to: m.pathname }] : [];
        })
        // A layout and its index page share an address: the step once.
        .filter((c, i, all) => i === 0 || all[i - 1].to.replace(/\/$/, '') !== c.to.replace(/\/$/, '')),
    structuralSharing: true,
  });
}

export function SiteHeader() {
  const crumbs = useCrumbs();
  const { resolved, setChoice } = useTheme();
  const last = crumbs[crumbs.length - 1]?.label;

  useEffect(() => {
    document.title = last ? `${last} · KentOS Bulut` : 'KentOS Bulut';
  }, [last]);

  return (
    <header className="bg-background/80 sticky top-0 z-20 flex h-14 shrink-0 items-center gap-2 border-b px-3 backdrop-blur md:rounded-t-xl md:px-4">
      <SidebarTrigger className="-ml-1" />
      <Separator orientation="vertical" className="mr-1 data-[orientation=vertical]:h-4" />
      <Breadcrumb className="min-w-0 flex-1">
        <BreadcrumbList className="flex-nowrap">
          {crumbs.map((c, i) => (
            <Fragment key={c.to}>
              {i > 0 && <BreadcrumbSeparator className="hidden md:block" />}
              <BreadcrumbItem className={i < crumbs.length - 1 ? 'hidden md:inline-flex' : 'min-w-0'}>
                {i < crumbs.length - 1 ? (
                  <BreadcrumbLink asChild>
                    <Link to={c.to}>{c.label}</Link>
                  </BreadcrumbLink>
                ) : (
                  <BreadcrumbPage className="truncate">{c.label}</BreadcrumbPage>
                )}
              </BreadcrumbItem>
            </Fragment>
          ))}
        </BreadcrumbList>
      </Breadcrumb>
      <div className="flex items-center gap-1">
        <CommandMenu />
        <NotificationsMenu />
        <Button
          variant="ghost"
          size="icon"
          aria-label={resolved === 'dark' ? 'Açık tema' : 'Koyu tema'}
          onClick={() => setChoice(resolved === 'dark' ? 'light' : 'dark')}
        >
          {resolved === 'dark' ? <Sun /> : <Moon />}
        </Button>
      </div>
    </header>
  );
}
