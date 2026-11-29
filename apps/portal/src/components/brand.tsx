// The KentOS mark (DESIGN.md §2): a navy tile, the K with its survey point; the product's name beside it.
import { useId } from 'react';
import { cn } from '@/lib/utils';

export function BrandMark({ className }: { className?: string }) {
  const id = useId();
  return (
    <svg viewBox="0 0 22 22" aria-hidden="true" className={cn('size-8 shrink-0', className)}>
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#4677d6" />
          <stop offset="1" stopColor="#1f4a96" />
        </linearGradient>
      </defs>
      <rect x="0.5" y="0.5" width="21" height="21" rx="6" fill={`url(#${id})`} />
      <rect x="1.3" y="1.3" width="19.4" height="19.4" rx="5.2" fill="none" stroke="rgba(255,255,255,.22)" strokeWidth=".8" />
      <g fill="none" stroke="#fff" strokeWidth="2.1" strokeLinecap="round" strokeLinejoin="round">
        <path d="M7.6 5.6v10.8M7.6 11.2l6.4-5.6M10.2 9.3l4.2 7.1" />
      </g>
      <circle cx="10.2" cy="9.3" r="1.6" fill="#fff" />
    </svg>
  );
}

export function Brand({ className, subtitle = 'Bulut' }: { className?: string; subtitle?: string }) {
  return (
    <div className={cn('flex items-center gap-2.5', className)}>
      <BrandMark />
      <div className="grid leading-tight">
        <span className="text-[15px] font-semibold tracking-tight">KentOS</span>
        <span className="text-muted-foreground text-xs">{subtitle}</span>
      </div>
    </div>
  );
}
