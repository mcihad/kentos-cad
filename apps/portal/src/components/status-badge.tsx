// A state as a badge (ReUI's badge): the catalog's tone gives its colour, the server's label its words.
import { Badge } from '@/components/reui/badge';
import type { Tone } from '@/lib/catalog';
import { cn } from '@/lib/utils';

const VARIANT = {
  neutral: 'secondary',
  info: 'info-light',
  warning: 'warning-light',
  success: 'success-light',
  danger: 'destructive-light',
} as const;

const DOT: Record<Tone, string> = {
  neutral: 'bg-muted-foreground',
  info: 'bg-info',
  warning: 'bg-warning',
  success: 'bg-success',
  danger: 'bg-destructive',
};

export function StatusBadge({ tone, children, className, dot = true }: { tone: Tone; children: React.ReactNode; className?: string; dot?: boolean }) {
  return (
    <Badge variant={VARIANT[tone]} size="lg" radius="full" className={cn('gap-1.5 px-2', className)}>
      {dot && <span className={cn('size-1.5 rounded-full', DOT[tone])} aria-hidden="true" />}
      {children}
    </Badge>
  );
}
