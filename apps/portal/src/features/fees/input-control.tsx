// One input of a fee tariff as a control (docs/adr/9003): a number (with its unit), a choice or a yes/no, its value as
// the server reads it. The dossier's assessment and the tariff's trial ask the same inputs the same way.
import { useState } from 'react';
import type { FeeParameter } from '@/api/types';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { decimal, parseDecimal } from '@/lib/format';

export type Value = number | string | boolean;

/** One input of the tariff as a control; `onValue` gets its value as the server reads it. */
export function InputControl({ p, onValue, initial, idPrefix = 'fee' }: { p: FeeParameter; onValue: (v: Value | null) => void; initial?: Value; idPrefix?: string }) {
  const id = `${idPrefix}-${p.key}`;
  const [text, setText] = useState(typeof initial === 'number' ? decimal(initial) : typeof initial === 'string' && p.kind === 'number' ? initial : '');
  return (
    <Field>
      <FieldLabel htmlFor={id}>
        {p.label}
        {p.required && (
          <span className="text-destructive" aria-hidden="true">
            *
          </span>
        )}
      </FieldLabel>
      {p.kind === 'choice' ? (
        <Select defaultValue={typeof initial === 'string' ? initial : undefined} onValueChange={(v) => onValue(v || null)}>
          <SelectTrigger id={id} className="w-full">
            <SelectValue placeholder="Seçin" />
          </SelectTrigger>
          <SelectContent>
            {p.choices.map((c) => (
              <SelectItem key={c.value} value={c.value}>
                {c.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      ) : p.kind === 'flag' ? (
        <label className="flex h-9 items-center gap-2 text-sm">
          <Checkbox id={id} defaultChecked={initial === true} onCheckedChange={(v) => onValue(v === true)} /> Evet
        </label>
      ) : p.unit ? (
        <InputGroup>
          <InputGroupInput
            id={id}
            inputMode="decimal"
            autoComplete="off"
            className="tabular"
            value={text}
            onChange={(e) => {
              setText(e.target.value);
              onValue(e.target.value.trim() ? (parseDecimal(e.target.value) ?? e.target.value) : null);
            }}
          />
          <InputGroupAddon align="inline-end">
            <InputGroupText>{p.unit}</InputGroupText>
          </InputGroupAddon>
        </InputGroup>
      ) : (
        <Input
          id={id}
          inputMode="decimal"
          autoComplete="off"
          className="tabular"
          value={text}
          onChange={(e) => {
            setText(e.target.value);
            onValue(e.target.value.trim() ? (parseDecimal(e.target.value) ?? e.target.value) : null);
          }}
        />
      )}
      {p.help && <FieldDescription>{p.help}</FieldDescription>}
    </Field>
  );
}
