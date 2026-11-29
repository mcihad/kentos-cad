// The portal's forms (docs/adr/9005): TanStack Form with shadcn/ui's fields. A field shows its error once it was
// left or the form was sent; the server's refusal of one field (ApiError.path) is put on that field.
import { createFormHook, createFormHookContexts } from '@tanstack/react-form';
import { CircleAlert } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';
import { DatePicker } from '@/components/date-picker';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';

export const { fieldContext, formContext, useFieldContext, useFormContext } = createFormHookContexts();

/** A validator's errors as the field shows them: strings, or Standard Schema issues. */
function errorsOf(errors: unknown[]): { message: string }[] {
  return errors
    .map((e) => (typeof e === 'string' ? e : e && typeof e === 'object' && 'message' in e ? String((e as { message: unknown }).message) : ''))
    .filter(Boolean)
    .map((message) => ({ message }));
}

function useShownErrors() {
  const field = useFieldContext<unknown>();
  const meta = field.state.meta;
  const shown = meta.isTouched || meta.errorMap.onSubmit !== undefined ? errorsOf(meta.errors) : [];
  return { field, errors: shown, invalid: shown.length > 0 };
}

type Common = { label: ReactNode; description?: ReactNode; required?: boolean; className?: string };

/** The box's own classes (a monospaced key, tabular figures), apart from the field's. */
type Box = { inputClassName?: string };

function Label({ htmlFor, label, required }: { htmlFor: string; label: ReactNode; required?: boolean }) {
  return (
    <FieldLabel htmlFor={htmlFor}>
      {label}
      {required && (
        <span className="text-destructive" aria-hidden="true">
          *
        </span>
      )}
    </FieldLabel>
  );
}

function TextField({
  label,
  description,
  required,
  className,
  inputClassName,
  ...input
}: Common & Box & Omit<ComponentProps<typeof Input>, 'value' | 'onChange' | 'onBlur' | 'name' | 'id' | 'className'>) {
  const { field, errors, invalid } = useShownErrors();
  return (
    <Field data-invalid={invalid} className={className}>
      <Label htmlFor={field.name} label={label} required={required} />
      <Input
        id={field.name}
        name={field.name}
        value={(field.state.value as string | undefined) ?? ''}
        onBlur={field.handleBlur}
        onChange={(e) => field.handleChange(e.target.value)}
        aria-invalid={invalid}
        required={required}
        className={inputClassName}
        {...input}
      />
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldError errors={errors} />
    </Field>
  );
}

function TextareaField({
  label,
  description,
  required,
  className,
  inputClassName,
  ...input
}: Common & Box & Omit<ComponentProps<typeof Textarea>, 'value' | 'onChange' | 'onBlur' | 'name' | 'id' | 'className'>) {
  const { field, errors, invalid } = useShownErrors();
  return (
    <Field data-invalid={invalid} className={className}>
      <Label htmlFor={field.name} label={label} required={required} />
      <Textarea
        id={field.name}
        name={field.name}
        value={(field.state.value as string | undefined) ?? ''}
        onBlur={field.handleBlur}
        onChange={(e) => field.handleChange(e.target.value)}
        aria-invalid={invalid}
        className={inputClassName}
        {...input}
      />
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldError errors={errors} />
    </Field>
  );
}

/** A day, on the Turkish calendar; its value YYYY-MM-DD, empty when none. */
function DateField({
  label,
  description,
  required,
  className,
  placeholder,
  clearable,
  disabled,
}: Common & { placeholder?: string; clearable?: boolean; disabled?: boolean }) {
  const { field, errors, invalid } = useShownErrors();
  return (
    <Field data-invalid={invalid} className={className}>
      <Label htmlFor={field.name} label={label} required={required} />
      <DatePicker
        id={field.name}
        value={(field.state.value as string | undefined) ?? ''}
        onChange={(v) => field.handleChange(v)}
        onBlur={field.handleBlur}
        placeholder={placeholder}
        clearable={clearable ?? !required}
        disabled={disabled}
        invalid={invalid}
      />
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldError errors={errors} />
    </Field>
  );
}

export type Option = { value: string; label: string; hint?: string };

function SelectField({
  label,
  description,
  required,
  className,
  options,
  placeholder = 'Seçin',
  disabled,
}: Common & { options: Option[]; placeholder?: string; disabled?: boolean }) {
  const { field, errors, invalid } = useShownErrors();
  const value = (field.state.value as string | undefined) ?? '';
  return (
    <Field data-invalid={invalid} className={className}>
      <Label htmlFor={field.name} label={label} required={required} />
      <Select
        name={field.name}
        value={value || undefined}
        disabled={disabled}
        onValueChange={(v) => {
          field.handleChange(v);
          field.handleBlur();
        }}
      >
        <SelectTrigger id={field.name} aria-invalid={invalid} className="w-full">
          <SelectValue placeholder={placeholder} />
        </SelectTrigger>
        <SelectContent>
          {options.map((o) => (
            <SelectItem key={o.value} value={o.value}>
              {o.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {description && <FieldDescription>{description}</FieldDescription>}
      <FieldError errors={errors} />
    </Field>
  );
}

function SwitchField({ label, description, className, disabled }: Common & { disabled?: boolean }) {
  const { field } = useShownErrors();
  return (
    <Field orientation="horizontal" className={className}>
      <FieldContent>
        <FieldLabel htmlFor={field.name}>{label}</FieldLabel>
        {description && <FieldDescription>{description}</FieldDescription>}
      </FieldContent>
      <Switch
        id={field.name}
        name={field.name}
        checked={Boolean(field.state.value)}
        disabled={disabled}
        onCheckedChange={(v) => field.handleChange(v)}
      />
    </Field>
  );
}

function CheckboxField({ label, description, className, disabled }: Common & { disabled?: boolean }) {
  const { field, errors, invalid } = useShownErrors();
  return (
    <Field orientation="horizontal" data-invalid={invalid} className={className}>
      <Checkbox
        id={field.name}
        name={field.name}
        checked={Boolean(field.state.value)}
        disabled={disabled}
        onCheckedChange={(v) => field.handleChange(v === true)}
      />
      <FieldContent>
        <FieldLabel htmlFor={field.name}>{label}</FieldLabel>
        {description && <FieldDescription>{description}</FieldDescription>}
        <FieldError errors={errors} />
      </FieldContent>
    </Field>
  );
}

function SubmitButton({ children, className, size }: { children: ReactNode; className?: string; size?: ComponentProps<typeof Button>['size'] }) {
  const form = useFormContext();
  return (
    <form.Subscribe selector={(s) => [s.isSubmitting] as const}>
      {([busy]) => (
        <Button type="submit" disabled={busy} className={className} size={size}>
          {busy && <Spinner />}
          {children}
        </Button>
      )}
    </form.Subscribe>
  );
}

export const { useAppForm, withForm } = createFormHook({
  fieldContext,
  formContext,
  fieldComponents: { TextField, TextareaField, SelectField, SwitchField, CheckboxField, DateField },
  formComponents: { SubmitButton },
});

/** The server's refusal of a whole form, above its buttons. */
export function FormFailure({ message }: { message: string | null }) {
  if (!message) return null;
  return (
    <Alert variant="destructive">
      <CircleAlert />
      <AlertDescription>{message}</AlertDescription>
    </Alert>
  );
}
