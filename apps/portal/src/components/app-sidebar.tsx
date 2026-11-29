// The portal's sidebar (docs/adr/9000 §8, 9005): where the person works (the switcher), that place's pages with what
// waits there, and the person's own menu at the foot.
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { Link, useLocation, useMatches, useRouter } from '@tanstack/react-router';
import {
  Bell,
  BadgeCheck,
  Building2,
  Check,
  ChevronsUpDown,
  KeyRound,
  LogOut,
  Monitor,
  Moon,
  ShieldCheck,
  Sun,
  UserRound,
} from 'lucide-react';
import { orgSummaryQuery, platformSummaryQuery, proSummaryQuery } from '@/api/queries';
import { portal } from '@/api/portal';
import { BrandMark } from '@/components/brand';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarRail,
  useSidebar,
} from '@/components/ui/sidebar';
import { useCatalog, useMe, useWorkContext } from '@/hooks/use-session';
import { categoryLabel, professionLabel, roleLabel } from '@/lib/catalog';
import { contextKey, contextsOf, homePath, type WorkContext } from '@/lib/contexts';
import { initials } from '@/lib/format';
import { countOf, navOf, type NavCounts } from '@/lib/nav';
import { type ThemeChoice, useTheme } from '@/lib/theme';

function useCounts(c: WorkContext | null): NavCounts {
  const admin = useQuery({ ...platformSummaryQuery, enabled: c?.kind === 'admin' });
  const tenant = c?.kind === 'org' && c.org.category === 'municipality' ? c.org.tenantId : '';
  const org = useQuery({ ...orgSummaryQuery(tenant), enabled: tenant !== '' });
  const pro = useQuery({ ...proSummaryQuery, enabled: c?.kind === 'pro' });
  if (c?.kind === 'admin') return { professionals: admin.data?.pendingProfessionals };
  if (c?.kind === 'org') {
    return {
      applications: countOf(org.data, 'application', ['submitted', 'in_review']),
      transfers: countOf(org.data, 'transfer', ['delivered']),
    };
  }
  if (c?.kind === 'pro') {
    return {
      applications: countOf(pro.data, 'application', ['changes_requested']),
      transfers: countOf(pro.data, 'transfer', ['sent', 'accepted', 'revision_requested']),
    };
  }
  return {};
}

function useContextName() {
  const me = useMe();
  const catalog = useCatalog();
  return (c: WorkContext) => {
    switch (c.kind) {
      case 'admin':
        return { name: 'Sistem yönetimi', role: 'Platform yöneticisi', icon: ShieldCheck };
      case 'org':
        return {
          name: c.org.tenantName,
          role: c.org.usable ? `${categoryLabel(c.org.category)} · ${roleLabel(c.org.role)}` : 'Üyelik kullanılamıyor',
          icon: Building2,
        };
      case 'pro':
        return { name: 'Mesleki çalışma', role: professionLabel(catalog, me.professional?.profession) || 'Meslek mensubu', icon: BadgeCheck };
    }
  };
}

function ContextSwitcher({ current }: { current: WorkContext | null }) {
  const me = useMe();
  const router = useRouter();
  const { isMobile } = useSidebar();
  const nameOf = useContextName();
  const all = contextsOf(me);
  if (!current) {
    return (
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton size="lg">
            <span className="flex size-8 shrink-0 items-center justify-center">
              <BrandMark className="size-8" />
            </span>
            <span className="font-semibold">KentOS Bulut</span>
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
    );
  }
  const shown = nameOf(current);
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton size="lg" className="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground">
              <span className="flex size-8 shrink-0 items-center justify-center">
                <BrandMark className="size-8" />
              </span>
              <div className="grid flex-1 text-left text-sm leading-tight">
                <span className="truncate font-semibold">{shown.name}</span>
                <span className="text-muted-foreground truncate text-xs">{shown.role}</span>
              </div>
              {all.length > 1 && <ChevronsUpDown className="ml-auto" />}
            </SidebarMenuButton>
          </DropdownMenuTrigger>
          {all.length > 1 && (
            <DropdownMenuContent className="min-w-64 rounded-lg" align="start" side={isMobile ? 'bottom' : 'right'} sideOffset={4}>
              <DropdownMenuLabel className="text-muted-foreground text-xs">Çalışma yeri</DropdownMenuLabel>
              {all.map((c) => {
                const n = nameOf(c);
                const Icon = n.icon;
                const on = contextKey(c) === contextKey(current);
                return (
                  <DropdownMenuItem key={contextKey(c)} className="gap-2 p-2" onSelect={() => router.history.push(homePath(c))}>
                    <span className="flex size-7 items-center justify-center rounded-md border">
                      <Icon className="size-4" />
                    </span>
                    <span className="grid flex-1 leading-tight">
                      <span className="truncate">{n.name}</span>
                      <span className="text-muted-foreground truncate text-xs">{n.role}</span>
                    </span>
                    {on && <Check className="size-4" />}
                  </DropdownMenuItem>
                );
              })}
            </DropdownMenuContent>
          )}
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}

export function NavUser() {
  const me = useMe();
  const client = useQueryClient();
  const router = useRouter();
  const { isMobile } = useSidebar();
  const { choice, setChoice } = useTheme();
  const name = me.user.displayName;
  const logout = async () => {
    try {
      await portal.logout();
    } finally {
      client.clear();
      router.history.push('/giris');
    }
  };
  return (
    <SidebarMenu>
      <SidebarMenuItem>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <SidebarMenuButton size="lg" className="data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground">
              <Avatar className="size-8 rounded-lg">
                <AvatarFallback className="bg-primary/10 text-primary rounded-lg text-xs font-semibold">{initials(name)}</AvatarFallback>
              </Avatar>
              <div className="grid flex-1 text-left text-sm leading-tight">
                <span className="truncate font-medium">{name}</span>
                <span className="text-muted-foreground truncate text-xs">{me.login ?? me.user.email ?? ''}</span>
              </div>
              <ChevronsUpDown className="ml-auto size-4" />
            </SidebarMenuButton>
          </DropdownMenuTrigger>
          <DropdownMenuContent className="min-w-60 rounded-lg" side={isMobile ? 'bottom' : 'right'} align="end" sideOffset={4}>
            <DropdownMenuLabel className="p-0 font-normal">
              <div className="flex items-center gap-2 px-1 py-1.5 text-left text-sm">
                <Avatar className="size-8 rounded-lg">
                  <AvatarFallback className="bg-primary/10 text-primary rounded-lg text-xs font-semibold">{initials(name)}</AvatarFallback>
                </Avatar>
                <div className="grid flex-1 leading-tight">
                  <span className="truncate font-medium">{name}</span>
                  <span className="text-muted-foreground truncate text-xs">{me.user.email ?? me.login ?? ''}</span>
                </div>
              </div>
            </DropdownMenuLabel>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
              <DropdownMenuItem asChild>
                <Link to="/hesabim">
                  <KeyRound /> Hesabım
                </Link>
              </DropdownMenuItem>
              {me.professional && (
                <DropdownMenuItem asChild>
                  <Link to="/mesleki/profil">
                    <UserRound /> Meslek profilim
                  </Link>
                </DropdownMenuItem>
              )}
              <DropdownMenuItem asChild>
                <Link to="/bildirimler">
                  <Bell /> Bildirimler
                  {me.unread > 0 && <DropdownMenuShortcut>{me.unread}</DropdownMenuShortcut>}
                </Link>
              </DropdownMenuItem>
              <DropdownMenuSub>
                <DropdownMenuSubTrigger>
                  {choice === 'dark' ? <Moon /> : choice === 'light' ? <Sun /> : <Monitor />} Görünüm
                </DropdownMenuSubTrigger>
                <DropdownMenuSubContent>
                  <DropdownMenuRadioGroup value={choice} onValueChange={(v) => setChoice(v as ThemeChoice)}>
                    <DropdownMenuRadioItem value="light">Açık</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="dark">Koyu</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="system">Sistemle aynı</DropdownMenuRadioItem>
                  </DropdownMenuRadioGroup>
                </DropdownMenuSubContent>
              </DropdownMenuSub>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuItem onSelect={() => void logout()}>
              <LogOut /> Oturumu kapat
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </SidebarMenuItem>
    </SidebarMenu>
  );
}

export function AppSidebar() {
  const current = useWorkContext();
  const path = useLocation({ select: (l) => l.pathname });
  const section = useMatches({
    select: (ms) => ms.map((m) => (m.loaderData as { section?: string } | undefined)?.section).findLast(Boolean),
  });
  const counts = useCounts(current);
  const groups = current ? navOf(current, counts) : [];
  return (
    <Sidebar collapsible="icon" variant="inset">
      <SidebarHeader>
        <ContextSwitcher current={current} />
      </SidebarHeader>
      <SidebarContent>
        {groups.map((g) => (
          <SidebarGroup key={g.label}>
            <SidebarGroupLabel>{g.label}</SidebarGroupLabel>
            <SidebarMenu>
              {g.items.map((item) => {
                const Icon = item.icon;
                const active = item.active(path) || (section !== undefined && item.section === section);
                return (
                  <SidebarMenuItem key={item.label}>
                    <SidebarMenuButton asChild isActive={active} tooltip={item.label}>
                      <Link {...item.link}>
                        <Icon />
                        <span>{item.label}</span>
                      </Link>
                    </SidebarMenuButton>
                    {item.count ? <SidebarMenuBadge className="bg-primary/10 text-primary">{item.count}</SidebarMenuBadge> : null}
                  </SidebarMenuItem>
                );
              })}
            </SidebarMenu>
          </SidebarGroup>
        ))}
      </SidebarContent>
      <SidebarFooter>
        <NavUser />
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  );
}
