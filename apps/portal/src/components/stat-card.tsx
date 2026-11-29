// A figure on an overview: what it counts, the number, a line on what it means; a link to the list it counts.
import { type LinkOptions, Link } from '@tanstack/react-router';
import { ArrowUpRight, type LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { cn } from '@/lib/utils';

export function StatCard({
  label,
  value,
  hint,
  icon: Icon,
  link,
  tone = 'default',
  className,
}: {
  label: string;
  value: ReactNode;
  hint?: ReactNode;
  icon?: LucideIcon;
  link?: LinkOptions;
  tone?: 'default' | 'warning' | 'danger' | 'success';
  /** The figure's place in its grid (a span). */
  className?: string;
}) {
  const body = (
    <Card className={cn('group relative h-full gap-3 py-5 transition-colors', link && 'hover:border-primary/40 hover:bg-accent/30', !link && className)}>
      <CardHeader className="flex flex-row items-center justify-between gap-2 px-5">
        <CardDescription className="text-sm font-medium">{label}</CardDescription>
        {Icon && (
          <span
            className={cn(
              'flex size-8 items-center justify-center rounded-lg',
              tone === 'warning' && 'bg-warning/10 text-warning-foreground',
              tone === 'danger' && 'bg-destructive/10 text-destructive',
              tone === 'success' && 'bg-success/10 text-success-foreground',
              tone === 'default' && 'bg-primary/10 text-primary',
            )}
          >
            <Icon className="size-4" />
          </span>
        )}
      </CardHeader>
      <CardContent className="flex flex-col gap-1 px-5">
        <CardTitle className="tabular text-3xl font-semibold tracking-tight">{value}</CardTitle>
        {hint && <p className="text-muted-foreground text-xs">{hint}</p>}
      </CardContent>
      {link && <ArrowUpRight className="text-muted-foreground absolute top-5 right-14 size-4 opacity-0 transition-opacity group-hover:opacity-100" />}
    </Card>
  );
  return link ? (
    <Link {...link} className={cn('focus-visible:ring-ring rounded-xl focus-visible:ring-2 focus-visible:outline-none', className)}>
      {body}
    </Link>
  ) : (
    body
  );
}
