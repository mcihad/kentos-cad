// The holidays the legal deadlines are counted over (docs/adr/9000 §19): a year's days, the law's fixed ones and the
// religious ones the administrators add when their dates are announced.
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { ChevronLeft, ChevronRight, Plus, Trash2, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { holidaysQuery } from '@/api/queries';
import { holidays as api } from '@/api/portal';
import { FormFailure, useAppForm } from '@/components/form';
import { Section } from '@/components/page';
import { Badge } from '@/components/reui/badge';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { messageOf } from '@/lib/errors';
import { day } from '@/lib/format';

export function Holidays() {
  const qc = useQueryClient();
  const [year, setYear] = useState(new Date().getFullYear());
  const list = useQuery(holidaysQuery(year));
  const [failure, setFailure] = useState<string | null>(null);
  const religious = (list.data ?? []).filter((d) => !d.fixed).length;
  const form = useAppForm({
    defaultValues: { day: '', name: '', halfDay: false },
    validators: { onSubmit: z.object({ day: z.string().min(1, 'Günü seçin.'), name: z.string().trim().min(2, 'Tatilin adını yazın.'), halfDay: z.boolean() }) },
    onSubmit: async ({ value: v, formApi }) => {
      setFailure(null);
      try {
        await api.add({ day: v.day, name: v.name.trim(), halfDay: v.halfDay });
        toast.success('Tatil eklendi; süreler yeniden hesaplanır.');
        formApi.reset();
        const y = Number(v.day.slice(0, 4)) || year;
        setYear(y);
        await qc.invalidateQueries({ queryKey: ['holidays'] });
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  const remove = async (d: string) => {
    try {
      await api.remove(d);
      toast.success('Tatil kaldırıldı.');
      await qc.invalidateQueries({ queryKey: ['holidays'] });
    } catch (e) {
      toast.error(messageOf(e));
    }
  };
  return (
    <Section
      title="Tatil takvimi"
      description="Yasal sürenin son günü hafta sonuna ya da tatile denk gelirse süre ilk iş gününe uzar (2577 sayılı İYUK m.8). Sabit tatiller 2429 sayılı Kanun’dandır; dinî bayramlar her yıl buraya yazılır. İdari izin tatil değildir, süreyi uzatmaz."
      action={
        <div className="flex items-center gap-1">
          <Button variant="ghost" size="icon-sm" aria-label="Önceki yıl" onClick={() => setYear((y) => y - 1)}>
            <ChevronLeft />
          </Button>
          <span className="tabular w-12 text-center text-sm font-semibold">{year}</span>
          <Button variant="ghost" size="icon-sm" aria-label="Sonraki yıl" onClick={() => setYear((y) => y + 1)}>
            <ChevronRight />
          </Button>
        </div>
      }
    >
      <div className="flex flex-col gap-4 p-5">
        {list.isPending ? (
          <Skeleton className="h-40 w-full" />
        ) : (
          <>
            {religious ? (
              <p className="text-muted-foreground text-sm">
                {year} yılında {religious} dinî bayram günü yazılı; arife yarım gündür ve süre için iş günü sayılır.
              </p>
            ) : (
              <Alert className="border-warning/30 bg-warning/5">
                <TriangleAlert className="text-warning-foreground" />
                <AlertDescription>
                  {year} yılının dinî bayramları yazılmamış: o yıla denk gelen süreler bayramda uzamaz. Diyanet'in açıkladığı günleri ekleyin.
                </AlertDescription>
              </Alert>
            )}
            <ul className="divide-y rounded-lg border">
              {(list.data ?? []).map((d) => (
                <li key={d.day} className="flex items-center gap-3 px-4 py-2.5">
                  <span className="tabular w-28 shrink-0 text-sm">{day(d.day)}</span>
                  <span className="min-w-0 flex-1 truncate text-sm">{d.name}</span>
                  {d.fixed ? (
                    <Badge variant="secondary" radius="full">
                      2429 sayılı Kanun
                    </Badge>
                  ) : d.halfDay ? (
                    <Badge variant="info-light" radius="full">
                      Yarım gün
                    </Badge>
                  ) : (
                    <Badge variant="success-light" radius="full">
                      Tam gün
                    </Badge>
                  )}
                  <span className="w-8">
                    {!d.fixed && (
                      <Button variant="ghost" size="icon-sm" aria-label={`${d.name} gününü kaldır`} onClick={() => void remove(d.day)}>
                        <Trash2 />
                      </Button>
                    )}
                  </span>
                </li>
              ))}
            </ul>
          </>
        )}
        <form
          noValidate
          className="bg-muted/20 flex flex-col gap-4 rounded-lg border p-4"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <div className="text-sm font-medium">Tatil ekle</div>
          <FieldGroup className="grid gap-4 sm:grid-cols-[180px_minmax(0,1fr)]">
            <form.AppField name="day">{(f) => <f.DateField label="Gün" required />}</form.AppField>
            <form.AppField name="name">{(f) => <f.TextField label="Adı" required placeholder="Ramazan Bayramı 1. gün" />}</form.AppField>
          </FieldGroup>
          <form.AppField name="halfDay">{(f) => <f.CheckboxField label="Yarım gün (arife)" description="Süre için iş günü sayılır." />}</form.AppField>
          <FormFailure message={failure} />
          <div>
            <form.AppForm>
              <form.SubmitButton size="sm">
                <Plus /> Ekle
              </form.SubmitButton>
            </form.AppForm>
          </div>
        </form>
      </div>
    </Section>
  );
}
