// A fee tariff as its pages say it (docs/adr/9003): its state, its period, a rate table's bracket, an item's rule in
// words; and a number typed the Turkish way (1.250,50) into a cell.
import { useEffect, useState } from 'react';
import type { FeeDefinition, FeeParameterKind, FeeRule, FeeSchedule, FeeTableRow } from '@/api/types';
import { StatusBadge } from '@/components/status-badge';
import { Input } from '@/components/ui/input';
import type { Tone } from '@/lib/catalog';
import { day, decimal, parseDecimal } from '@/lib/format';
import { cn } from '@/lib/utils';

const STATE: Record<string, { label: string; tone: Tone }> = {
  draft: { label: 'Taslak', tone: 'info' },
  active: { label: 'Yürürlükte', tone: 'success' },
  retired: { label: 'Geçmiş', tone: 'neutral' },
};

export function ScheduleState({ s }: { s: Pick<FeeSchedule, 'state'> }) {
  const st = STATE[s.state] ?? STATE.draft;
  return <StatusBadge tone={st.tone}>{st.label}</StatusBadge>;
}

export const KIND_LABEL: Record<FeeParameterKind, string> = { number: 'Sayı', choice: 'Seçenek', flag: 'Evet / hayır' };

export function period(s: Pick<FeeSchedule, 'validFrom' | 'validTo'>): string {
  return s.validTo ? `${day(s.validFrom)} – ${day(s.validTo)}` : `${day(s.validFrom)}’den`;
}

export function bracket(r: FeeTableRow, unit: string): string {
  const u = unit ? ` ${unit}` : '';
  if (r.from != null && r.to != null) return `${decimal(r.from)}–${decimal(r.to)}${u}`;
  if (r.from != null) return `${decimal(r.from)}${u} ve üstü`;
  if (r.to != null) return `${decimal(r.to)}${u}’ye kadar`;
  return 'Her miktar';
}

export function RuleText({ def, rule }: { def: FeeDefinition; rule: FeeRule }) {
  const param = (k: string) => def.parameters.find((p) => p.key === k)?.label ?? k;
  if (rule.kind === 'fixed') return <span>Maktu {decimal(rule.amount)} TL</span>;
  if (rule.kind === 'per_unit')
    return (
      <span>
        {param(rule.quantity)} × {rule.table ? (def.tables.find((t) => t.key === rule.table)?.label ?? rule.table) : `${decimal(rule.rate ?? 0)} TL`}
      </span>
    );
  return <code className="bg-muted rounded px-1.5 py-0.5 font-mono text-xs">{rule.expression}</code>;
}

/** A Turkish decimal in a cell: committed when it parses, marked when it does not; empty is `null`. */
export function DecimalInput({
  value,
  onChange,
  label,
  disabled,
  className,
}: {
  value: number | null;
  onChange: (v: number | null) => void;
  label: string;
  disabled?: boolean;
  className?: string;
}) {
  const [text, setText] = useState(value == null ? '' : decimal(value));
  const [bad, setBad] = useState(false);
  useEffect(() => {
    setText(value == null ? '' : decimal(value));
    setBad(false);
  }, [value]);
  return (
    <Input
      inputMode="decimal"
      aria-label={label}
      aria-invalid={bad || undefined}
      disabled={disabled}
      value={text}
      className={cn('tabular h-8 text-right', className)}
      onChange={(e) => setText(e.target.value)}
      onBlur={() => {
        if (!text.trim()) {
          setBad(false);
          if (value !== null) onChange(null);
          return;
        }
        const v = parseDecimal(text);
        setBad(v == null);
        if (v != null && v !== value) onChange(v);
      }}
    />
  );
}
