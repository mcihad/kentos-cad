// A dossier's steps on its page (docs/adr/9000 §5): the buttons the server allows the reader now, the question each
// asks before it is taken (a refusal and a deficiency list need their words; a decision is said to be the portal's
// record, not the official letter), editing its particulars and removing a draft.
import { useRouter } from '@tanstack/react-router';
import { CircleAlert, Info, MoreHorizontal, PencilLine, Trash2, UserRoundPlus } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { dossier as api } from '@/api/portal';
import type { DossierAction, DossierDetail, DossierEdit } from '@/api/types';
import { useAppForm } from '@/components/form';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { FieldGroup } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import { useCatalog } from '@/hooks/use-session';
import { kindsOf } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { useDossierChanged } from './use-dossier';

type Ask = {
  title: string;
  lead?: string;
  note?: 'required' | 'optional';
  noteLabel?: string;
  noteHint?: string;
  caution?: string;
  confirm: string;
  danger?: boolean;
  done: string;
};

export function labelOf(a: DossierAction, d: DossierDetail): string {
  const application = d.summary.direction === 'application';
  switch (a) {
    case 'send':
      return application ? (d.summary.round > 0 ? 'Düzeltilmiş başvuruyu gönder' : 'Başvuruyu gönder') : 'İşi gönder';
    case 'withdraw':
      return 'Geri çek';
    case 'start_review':
      return 'İncelemeye al';
    case 'assign':
      return 'Sorumlu ata';
    case 'request_changes':
      return 'Düzeltme iste';
    case 'approve':
      return 'Onayla';
    case 'reject':
      return 'Reddet';
    case 'accept':
      return 'İşi üstlen';
    case 'decline':
      return 'Üstlenme';
    case 'deliver':
      return 'Teslim et';
    case 'request_revision':
      return 'Düzeltme iste';
    case 'complete':
      return 'Teslimi onayla';
    case 'cancel':
      return 'İptal et';
  }
}

const DECISION_CAUTION = 'Bu karar portalda dosyanın kaydına geçer; ıslak ya da elektronik imzalı resmî yazının yerine geçmez.';

function askOf(a: DossierAction, d: DossierDetail): Ask | null {
  const application = d.summary.direction === 'application';
  switch (a) {
    case 'send':
      return application
        ? {
            title: labelOf(a, d),
            lead: `${d.organization.name} başvuruyu ve hazırladığınız paketi görecek. Gönderilen dosyalar değiştirilmez.`,
            note: 'optional',
            noteLabel: 'Belediyeye not',
            confirm: 'Gönder',
            done: 'Başvuru gönderildi.',
          }
        : {
            title: 'İşi gönder',
            lead: 'Meslek mensubu işi ve paketi görecek; üstlenip üstlenmeyeceğini bildirecek.',
            note: 'optional',
            noteLabel: 'Meslek mensubuna not',
            confirm: 'Gönder',
            done: 'İş gönderildi.',
          };
    case 'withdraw':
      return {
        title: 'Başvuruyu geri çek',
        lead: 'Geri çekilen başvuru kapanır; yeniden başvurmak için yeni bir başvuru açarsınız.',
        note: 'optional',
        noteLabel: 'Belediyeye not',
        confirm: 'Geri çek',
        danger: true,
        done: 'Başvuru geri çekildi.',
      };
    case 'start_review':
    case 'assign':
      return null;
    case 'request_changes':
      return {
        title: 'Düzeltme iste',
        lead: 'Başvuru sahibi düzeltilmiş başvuruyu yeni bir sürüm olarak gönderir.',
        note: 'required',
        noteLabel: 'Eksik ve yanlışlar',
        noteHint: 'İmar Kanunu m.22: eksik ve yanlışlar bütün olarak, bir defada yazılır.',
        confirm: 'Düzeltme iste',
        done: 'Düzeltme istendi.',
      };
    case 'approve':
      return { title: 'Başvuruyu onayla', note: 'optional', noteLabel: 'Karar notu', caution: DECISION_CAUTION, confirm: 'Onayla', done: 'Başvuru onaylandı.' };
    case 'reject':
      return { title: 'Başvuruyu reddet', note: 'required', noteLabel: 'Ret gerekçesi', caution: DECISION_CAUTION, confirm: 'Reddet', danger: true, done: 'Başvuru reddedildi.' };
    case 'accept':
      return {
        title: 'İşi üstlen',
        lead: `${d.organization.name} işi üstlendiğinizi görecek. Teslim etmek için hazırladığınız dosyaları pakete ekleyip Teslim et'e basarsınız.`,
        note: 'optional',
        noteLabel: 'Belediyeye not',
        confirm: 'Üstlen',
        done: 'İşi üstlendiniz.',
      };
    case 'decline':
      return { title: 'İşi üstlenme', note: 'required', noteLabel: 'Neden', confirm: 'Üstlenme', danger: true, done: 'İşi üstlenmediğiniz bildirildi.' };
    case 'deliver':
      return {
        title: 'İşi teslim et',
        lead: 'Hazırladığınız paket teslim olarak gider; gönderilen dosyalar değiştirilmez.',
        note: 'optional',
        noteLabel: 'Teslim notu',
        confirm: 'Teslim et',
        done: 'İş teslim edildi.',
      };
    case 'request_revision':
      return { title: 'Teslimde düzeltme iste', note: 'required', noteLabel: 'Düzeltilecekler', confirm: 'Düzeltme iste', done: 'Düzeltme istendi.' };
    case 'complete':
      return {
        title: 'Teslimi onayla',
        lead: 'İş tamamlanır ve dosya kapanır.',
        note: 'optional',
        noteLabel: 'Karar notu',
        caution: DECISION_CAUTION,
        confirm: 'Onayla',
        done: 'Teslim onaylandı; iş tamamlandı.',
      };
    case 'cancel':
      return { title: 'Aktarımı iptal et', note: 'required', noteLabel: 'İptal nedeni', confirm: 'İptal et', danger: true, done: 'Aktarım iptal edildi.' };
  }
}

const FORWARD: DossierAction[] = ['send', 'start_review', 'accept', 'deliver', 'approve', 'complete'];
const STOPPING: DossierAction[] = ['reject', 'decline', 'cancel', 'withdraw'];

function take(d: DossierDetail, action: DossierAction, extra: { note?: string | null; assigneeId?: string | null } = {}) {
  return api.act(d.summary.id, { action, expectedStatus: d.summary.status, note: extra.note ?? null, assigneeId: extra.assigneeId ?? null, attachments: [] });
}

function StepDialog({ dossier, action, onClose }: { dossier: DossierDetail; action: DossierAction; onClose: () => void }) {
  const ask = askOf(action, dossier);
  const changed = useDossierChanged(dossier.summary.id);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { note: '' },
    validators: {
      onSubmit: ask?.note === 'required' ? z.object({ note: z.string().trim().min(1, `${ask.noteLabel ?? 'Not'} yazılmalı.`) }) : undefined,
    },
    onSubmit: async ({ value }) => {
      setFailure(null);
      try {
        await take(dossier, action, { note: value.note.trim() || null });
        toast.success(ask?.done ?? 'Kaydedildi.');
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  if (!ask) return null;
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-lg">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>{ask.title}</DialogTitle>
            {ask.lead && <DialogDescription>{ask.lead}</DialogDescription>}
          </DialogHeader>
          {ask.note && (
            <FieldGroup>
              <form.AppField name="note">
                {(f) => (
                  <f.TextareaField
                    label={ask.noteLabel ?? 'Not'}
                    required={ask.note === 'required'}
                    description={ask.noteHint}
                    rows={ask.note === 'required' ? 6 : 3}
                    autoFocus
                  />
                )}
              </form.AppField>
            </FieldGroup>
          )}
          {ask.caution && (
            <Alert>
              <Info />
              <AlertDescription>{ask.caution}</AlertDescription>
            </Alert>
          )}
          {failure && (
            <Alert variant="destructive">
              <CircleAlert />
              <AlertTitle>Adım atılamadı</AlertTitle>
              <AlertDescription>{failure}</AlertDescription>
            </Alert>
          )}
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.Subscribe selector={(s) => s.isSubmitting}>
              {(busy) => (
                <Button type="submit" variant={ask.danger ? 'destructive' : 'default'} disabled={busy}>
                  {busy && <Spinner />}
                  {ask.confirm}
                </Button>
              )}
            </form.Subscribe>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function AssignDialog({ dossier, onClose }: { dossier: DossierDetail; onClose: () => void }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { assigneeId: '' },
    validators: { onSubmit: z.object({ assigneeId: z.string().min(1, 'Bir sorumlu seçin.') }) },
    onSubmit: async ({ value }) => {
      try {
        await take(dossier, 'assign', { assigneeId: value.assigneeId });
        toast.success('Sorumlu atandı.');
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>Sorumlu ata</DialogTitle>
            <DialogDescription>Kurumda dosyalara bakabilen (en az düzenleyici) üyeler.</DialogDescription>
          </DialogHeader>
          <form.AppField name="assigneeId">
            {(f) => <f.SelectField label="Sorumlu" required options={dossier.assignees.map((a) => ({ value: a.userId, label: a.displayName }))} />}
          </form.AppField>
          {failure && (
            <Alert variant="destructive">
              <CircleAlert />
              <AlertDescription>{failure}</AlertDescription>
            </Alert>
          )}
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>
                <UserRoundPlus /> Ata
              </form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

const blank = (s: string) => (s.trim() ? s.trim() : null);

export function EditDossierDialog({ dossier, onClose }: { dossier: DossierDetail; onClose: () => void }) {
  const s = dossier.summary;
  const application = s.direction === 'application';
  const catalog = useCatalog();
  const changed = useDossierChanged(s.id);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: {
      kind: s.kind,
      title: s.title,
      description: dossier.description,
      neighbourhood: s.site.neighbourhood ?? '',
      block: s.site.block ?? '',
      parcel: s.site.parcel ?? '',
      province: s.site.province ?? '',
      district: s.site.district ?? '',
      address: s.site.address ?? '',
      ownerName: dossier.ownerName ?? '',
      dueOn: s.dueOn ?? '',
    },
    validators: {
      onSubmit: z.object({
        kind: z.string().min(1, 'Türü seçin.'),
        title: z.string().trim().min(3, 'Başlık yazın.'),
        description: z.string(),
        neighbourhood: z.string(),
        block: z.string(),
        parcel: z.string(),
        province: z.string(),
        district: z.string(),
        address: z.string(),
        ownerName: z.string(),
        dueOn: z.string(),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      const input: DossierEdit = {
        kind: v.kind,
        title: v.title.trim(),
        description: v.description,
        site: {
          province: blank(v.province),
          district: blank(v.district),
          neighbourhood: blank(v.neighbourhood),
          block: blank(v.block),
          parcel: blank(v.parcel),
          address: blank(v.address),
        },
        ownerName: application ? blank(v.ownerName) : null,
        dueOn: application ? null : blank(v.dueOn),
      };
      try {
        await api.edit(s.id, input);
        toast.success('Bilgiler kaydedildi.');
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-2xl">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>Bilgileri düzenle</DialogTitle>
            <DialogDescription>Dosya sizin tarafınızda hazırlanırken türünü, başlığını ve yerini değiştirebilirsiniz.</DialogDescription>
          </DialogHeader>
          <FieldGroup className="grid gap-4 sm:grid-cols-2">
            <form.AppField name="kind">
              {(f) => <f.SelectField label="Tür" required options={kindsOf(catalog, s.direction).map((k) => ({ value: k.code, label: k.label }))} />}
            </form.AppField>
            <form.AppField name="title">{(f) => <f.TextField label="Başlık" required />}</form.AppField>
            <form.AppField name="description">{(f) => <f.TextareaField label="Açıklama" rows={4} className="sm:col-span-2" />}</form.AppField>
            <form.AppField name="neighbourhood">{(f) => <f.TextField label="Mahalle" />}</form.AppField>
            <div className="grid grid-cols-2 gap-4">
              <form.AppField name="block">{(f) => <f.TextField label="Ada" />}</form.AppField>
              <form.AppField name="parcel">{(f) => <f.TextField label="Parsel" />}</form.AppField>
            </div>
            <form.AppField name="province">{(f) => <f.TextField label="İl" />}</form.AppField>
            <form.AppField name="district">{(f) => <f.TextField label="İlçe" />}</form.AppField>
            <form.AppField name="address">{(f) => <f.TextField label="Adres" className="sm:col-span-2" />}</form.AppField>
            {application ? (
              <form.AppField name="ownerName">
                {(f) => <f.TextField label="Yapı sahibi" description="Yalnız ad soyad; kimlik numarası yazmayın." />}
              </form.AppField>
            ) : (
              <form.AppField name="dueOn">{(f) => <f.DateField label="İstenen teslim günü" />}</form.AppField>
            )}
          </FieldGroup>
          {failure && (
            <Alert variant="destructive">
              <CircleAlert />
              <AlertDescription>{failure}</AlertDescription>
            </Alert>
          )}
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>Kaydet</form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function DeleteDraftDialog({ dossier, back, onClose }: { dossier: DossierDetail; back: string; onClose: () => void }) {
  const router = useRouter();
  const changed = useDossierChanged(dossier.summary.id);
  const [busy, setBusy] = useState(false);
  return (
    <AlertDialog open onOpenChange={(o) => !o && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Taslağı sil</AlertDialogTitle>
          <AlertDialogDescription>“{dossier.summary.title}” taslağı ve eklediğiniz dosyalar silinecek. Bu geri alınmaz.</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Vazgeç</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={busy}
            onClick={async (e) => {
              e.preventDefault();
              setBusy(true);
              try {
                await api.remove(dossier.summary.id);
                toast.success('Taslak silindi.');
                await changed();
                router.history.push(back);
              } catch (err) {
                toast.error(messageOf(err));
                setBusy(false);
              }
            }}
          >
            {busy && <Spinner />} Sil
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

/** The step buttons: the first forward step filled and last, refusals in the danger style, editing in a menu. */
export function DossierActions({ dossier, back }: { dossier: DossierDetail; back: string }) {
  const [open, setOpen] = useState<DossierAction | 'edit' | 'delete' | null>(null);
  const [starting, setStarting] = useState(false);
  const changed = useDossierChanged(dossier.summary.id);
  const primary = dossier.actions.find((a) => FORWARD.includes(a));
  const others = dossier.actions.filter((a) => a !== primary);
  const run = async (a: DossierAction) => {
    if (a !== 'start_review') {
      setOpen(a);
      return;
    }
    setStarting(true);
    try {
      await take(dossier, a);
      toast.success('Başvuru incelemeye alındı.');
      await changed();
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setStarting(false);
    }
  };
  return (
    <>
      {(dossier.canEdit || dossier.canDelete) && (
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="outline" size="icon" aria-label="Diğer işlemler">
              <MoreHorizontal />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            {dossier.canEdit && (
              <DropdownMenuItem onSelect={() => setOpen('edit')}>
                <PencilLine /> Bilgileri düzenle
              </DropdownMenuItem>
            )}
            {dossier.canEdit && dossier.canDelete && <DropdownMenuSeparator />}
            {dossier.canDelete && (
              <DropdownMenuItem variant="destructive" onSelect={() => setOpen('delete')}>
                <Trash2 /> Taslağı sil
              </DropdownMenuItem>
            )}
          </DropdownMenuContent>
        </DropdownMenu>
      )}
      {others.map((a) => (
        <Button
          key={a}
          variant="outline"
          className={STOPPING.includes(a) ? 'text-destructive hover:text-destructive border-destructive/30 hover:bg-destructive/5' : undefined}
          onClick={() => void run(a)}
        >
          {labelOf(a, dossier)}
        </Button>
      ))}
      {primary && (
        <Button onClick={() => void run(primary)} disabled={starting}>
          {starting && <Spinner />}
          {labelOf(primary, dossier)}
        </Button>
      )}
      {open === 'assign' && <AssignDialog dossier={dossier} onClose={() => setOpen(null)} />}
      {open === 'edit' && <EditDossierDialog dossier={dossier} onClose={() => setOpen(null)} />}
      {open === 'delete' && <DeleteDraftDialog dossier={dossier} back={back} onClose={() => setOpen(null)} />}
      {open && open !== 'assign' && open !== 'edit' && open !== 'delete' && <StepDialog dossier={dossier} action={open} onClose={() => setOpen(null)} />}
    </>
  );
}
