// The check of one professional (docs/adr/9000 §2): their registration as they gave it, compared with their chamber's
// records, and the decision with the reason the person reads.
import { useQueryClient } from '@tanstack/react-query';
import { Check, Info } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { platform } from '@/api/portal';
import type { ProfessionalStatus, ProfessionalView } from '@/api/types';
import { Fact } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import { useCatalog } from '@/hooks/use-session';
import { chamberOf, professionLabel, professionalStatus } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { initials, moment } from '@/lib/format';
import { FormFailure } from '@/components/form';

const DONE: Record<ProfessionalStatus, string> = {
  verified: 'Kayıt doğrulandı.',
  rejected: 'Kayıt onaylanmadı.',
  suspended: 'Kayıt askıya alındı.',
  pending: 'Kayıt beklemeye alındı.',
};

export function ReviewProfessional({ p, onClose }: { p: ProfessionalView; onClose: () => void }) {
  const catalog = useCatalog();
  const qc = useQueryClient();
  const [note, setNote] = useState(p.statusNote);
  const [busy, setBusy] = useState<ProfessionalStatus | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const st = professionalStatus(catalog, p.status);
  const decide = async (decision: ProfessionalStatus) => {
    setBusy(decision);
    setFailure(null);
    try {
      await platform.review(p.userId, decision, note.trim());
      toast.success(DONE[decision]);
      onClose();
      await qc.invalidateQueries({ queryKey: ['platform'] });
    } catch (e) {
      setFailure(messageOf(e));
      setBusy(null);
    }
  };
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>Meslek mensubu kaydı</DialogTitle>
          <DialogDescription>Sicil numarasını odanın kayıtlarıyla karşılaştırın.</DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-4">
          <div className="flex items-center gap-3">
            <Avatar className="size-11">
              <AvatarFallback>{initials(p.displayName)}</AvatarFallback>
            </Avatar>
            <div className="grid min-w-0 flex-1">
              <span className="truncate font-medium">{p.displayName}</span>
              <span className="text-muted-foreground truncate text-sm">{p.email ?? 'E-postası yok'}</span>
            </div>
            <StatusBadge tone={st.tone}>{st.label}</StatusBadge>
          </div>
          <dl className="divide-y rounded-lg border px-4">
            <Fact label="Meslek">{professionLabel(catalog, p.profession)}</Fact>
            <Fact label="Oda">{chamberOf(catalog, p.profession) || null}</Fact>
            <Fact label="Sicil no">
              <span className="tabular font-medium">{p.chamberNo}</span>
            </Fact>
            <Fact label="Büro">{p.officeName}</Fact>
            <Fact label="Telefon">{p.phone}</Fact>
            <Fact label="İl">{p.province}</Fact>
            <Fact label="Kayıt">{moment(p.createdAt)}</Fact>
          </dl>
          <Alert>
            <Info />
            <AlertTitle>Doğrulanan kişi belediyelere başvurabilir.</AlertTitle>
            <AlertDescription>Ona iş aktarılabilir; hesabının e-postası da doğrulanmış sayılır.</AlertDescription>
          </Alert>
          <Field>
            <FieldLabel htmlFor="review-note">Açıklama</FieldLabel>
            <Textarea id="review-note" rows={3} value={note} onChange={(e) => setNote(e.target.value)} />
            <FieldDescription>Onaylamıyor ya da askıya alıyorsanız gerekçeyi yazın; kişi bildirimde okur.</FieldDescription>
          </Field>
          <FormFailure message={failure} />
        </div>
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="outline">Vazgeç</Button>
          </DialogClose>
          {p.status === 'verified' ? (
            <Button variant="destructive" disabled={busy !== null} onClick={() => void decide('suspended')}>
              {busy === 'suspended' && <Spinner />} Askıya al
            </Button>
          ) : (
            <Button variant="destructive" disabled={busy !== null} onClick={() => void decide('rejected')}>
              {busy === 'rejected' && <Spinner />} Onaylama
            </Button>
          )}
          {p.status !== 'verified' && (
            <Button disabled={busy !== null} onClick={() => void decide('verified')}>
              {busy === 'verified' ? <Spinner /> : <Check />} Doğrula
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
