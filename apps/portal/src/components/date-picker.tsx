// A day chosen on a Turkish calendar (docs/adr/9005): shown as "29 Kasım 2026", kept as YYYY-MM-DD (the server's
// form). A browser's own date box shows the day in its own locale's order, so the same form read 11/29/2026 on one
// computer and 29.11.2026 on another.
import { CalendarDays, X } from 'lucide-react';
import { useState } from 'react';
import { tr } from 'react-day-picker/locale';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/utils';

const SHOWN = new Intl.DateTimeFormat('tr-TR', { day: 'numeric', month: 'long', year: 'numeric' });

/** YYYY-MM-DD as a local day; none for an empty or malformed text. */
export function dayOf(text: string | null | undefined): Date | undefined {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text ?? '');
  return m ? new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3])) : undefined;
}

export function textOf(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

export function DatePicker({
  value,
  onChange,
  id,
  placeholder = 'Gün seçin',
  disabled,
  clearable = false,
  invalid,
  className,
  onBlur,
  'aria-label': ariaLabel,
}: {
  value: string;
  onChange: (text: string) => void;
  id?: string;
  placeholder?: string;
  disabled?: boolean;
  /** Whether the day may be taken away (an optional day). */
  clearable?: boolean;
  invalid?: boolean;
  className?: string;
  onBlur?: () => void;
  'aria-label'?: string;
}) {
  const [open, setOpen] = useState(false);
  const day = dayOf(value);
  return (
    <Popover
      open={open}
      onOpenChange={(o) => {
        setOpen(o);
        if (!o) onBlur?.();
      }}
    >
      <PopoverTrigger asChild>
        <Button
          id={id}
          type="button"
          variant="outline"
          disabled={disabled}
          aria-invalid={invalid || undefined}
          aria-label={ariaLabel}
          className={cn('w-full justify-start gap-2 px-3 font-normal', !day && 'text-muted-foreground', className)}
        >
          <CalendarDays className="text-muted-foreground" />
          <span className="tabular truncate">{day ? SHOWN.format(day) : placeholder}</span>
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-auto p-0" align="start">
        <Calendar
          mode="single"
          locale={tr}
          captionLayout="dropdown"
          selected={day}
          defaultMonth={day}
          startMonth={new Date(2000, 0)}
          endMonth={new Date(new Date().getFullYear() + 10, 11)}
          onSelect={(d) => {
            onChange(d ? textOf(d) : '');
            setOpen(false);
            onBlur?.();
          }}
        />
        {clearable && day && (
          <div className="border-t p-2">
            <Button
              type="button"
              variant="ghost"
              size="sm"
              className="w-full"
              onClick={() => {
                onChange('');
                setOpen(false);
                onBlur?.();
              }}
            >
              <X /> Günü kaldır
            </Button>
          </div>
        )}
      </PopoverContent>
    </Popover>
  );
}
