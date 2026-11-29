// Changing the password (docs/adr/9000 §12): the current one, the new one twice; the other browsers and devices are
// signed out, the access tokens stay.
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { portal } from '@/api/portal';
import { FormFailure, useAppForm } from '@/components/form';
import { FormSection } from '@/components/page';
import { FieldGroup } from '@/components/ui/field';
import { messageOf } from '@/lib/errors';

export function PasswordForm() {
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { current: '', next: '', again: '' },
    validators: {
      onSubmit: z
        .object({
          current: z.string().min(1, 'Şimdiki parolanızı yazın.'),
          next: z.string().min(10, 'Yeni parola en az 10 karakter olmalı.'),
          again: z.string(),
        })
        .refine((v) => v.next === v.again, { message: 'İki parola aynı değil.', path: ['again'] }),
    },
    onSubmit: async ({ value: v, formApi }) => {
      setFailure(null);
      try {
        await portal.changePassword(v.current, v.next);
        formApi.reset();
        toast.success('Parolanız değişti; öbür oturumlarınız kapandı.');
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <form
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <FormSection title="Parola" description="Öbür tarayıcı ve cihazlardaki oturumlarınız kapanır; erişim anahtarlarınız kalır.">
        <div className="flex max-w-md flex-col gap-5">
          <FieldGroup>
            <form.AppField name="current">{(f) => <f.TextField label="Şimdiki parola" type="password" autoComplete="current-password" required />}</form.AppField>
            <form.AppField name="next">
              {(f) => <f.TextField label="Yeni parola" type="password" autoComplete="new-password" required description="En az 10 karakter." />}
            </form.AppField>
            <form.AppField name="again">{(f) => <f.TextField label="Yeni parola (yeniden)" type="password" autoComplete="new-password" required />}</form.AppField>
          </FieldGroup>
          <FormFailure message={failure} />
          <div>
            <form.AppForm>
              <form.SubmitButton>Parolayı değiştir</form.SubmitButton>
            </form.AppForm>
          </div>
        </div>
      </FormSection>
    </form>
  );
}
