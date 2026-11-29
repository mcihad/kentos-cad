// A dossier's flow on its page (docs/adr/9000 §5): its milestones and where it is among them, a stopped one marked.
// ReUI's stepper, read-only: the steps are the server's, not the reader's to choose.
import { Check, X } from 'lucide-react';
import type { DossierDetail } from '@/api/types';
import { Stepper, StepperIndicator, StepperItem, StepperNav, StepperSeparator, StepperTitle, StepperTrigger } from '@/components/reui/stepper';
import { cn } from '@/lib/utils';

type StepState = 'done' | 'current' | 'todo' | 'stopped';
type Step = { label: string; state: StepState };

/** The flow's milestones and where the dossier is among them. */
export function stepsOf(d: DossierDetail): Step[] {
  const s = d.summary.status;
  const mark = (labels: string[], reached: number, current: { at: number; label?: string; stopped?: boolean } | null): Step[] =>
    labels.map((label, i) => {
      if (current && i === current.at) return { label: current.label ?? label, state: current.stopped ? 'stopped' : 'current' };
      return { label, state: i < reached ? 'done' : 'todo' };
    });
  if (d.summary.direction === 'application') {
    const L = ['Taslak', 'Gönderildi', 'İncelemede', 'Karar'];
    switch (s) {
      case 'draft':
        return mark(L, 0, { at: 0 });
      case 'submitted':
        return mark(L, 1, { at: 1 });
      case 'in_review':
        return mark(L, 2, { at: 2 });
      case 'changes_requested':
        return mark(L, 2, { at: 2, label: 'Düzeltme istendi' });
      case 'approved':
        return mark(['Taslak', 'Gönderildi', 'İncelemede', 'Onaylandı'], 4, null);
      case 'rejected':
        return mark(L, 3, { at: 3, label: 'Reddedildi', stopped: true });
      default:
        return mark(L, 2, { at: 2, label: 'Geri çekildi', stopped: true });
    }
  }
  const L = ['Taslak', 'Gönderildi', 'Üstlenildi', 'Teslim edildi', 'Tamamlandı'];
  switch (s) {
    case 'draft':
      return mark(L, 0, { at: 0 });
    case 'sent':
      return mark(L, 2, { at: 2, label: 'Üstlenilmesi bekleniyor' });
    case 'accepted':
      return mark(L, 3, { at: 3, label: 'Hazırlanıyor' });
    case 'revision_requested':
      return mark(L, 3, { at: 3, label: 'Düzeltme istendi' });
    case 'delivered':
      return mark(L, 4, { at: 4, label: 'Onay bekleniyor' });
    case 'completed':
      return mark(L, 5, null);
    case 'declined':
      return mark(L, 2, { at: 2, label: 'Üstlenilmedi', stopped: true });
    default:
      return mark(L, 2, { at: 4, label: 'İptal edildi', stopped: true });
  }
}

/** On a phone: where the dossier is in one line, the flow as a bar of its steps. */
function CompactSteps({ steps, current }: { steps: Step[]; current: number }) {
  const at = current >= 0 ? steps[current] : null;
  const next = current >= 0 ? steps[current + 1] : undefined;
  return (
    <div className="flex flex-col gap-2.5 md:hidden" aria-label="Dosyanın akışı">
      <div className="flex items-baseline justify-between gap-3 text-sm">
        <span className={cn('font-medium', at?.state === 'stopped' && 'text-destructive')}>{at ? at.label : steps[steps.length - 1].label}</span>
        <span className="text-muted-foreground tabular text-xs">
          {at ? `${current + 1}. adım / ${steps.length}` : 'Tamamlandı'}
        </span>
      </div>
      <div className="flex gap-1">
        {steps.map((st) => (
          <span
            key={st.label}
            className={cn(
              'h-1.5 flex-1 rounded-full',
              st.state === 'done' && 'bg-primary',
              st.state === 'current' && 'bg-primary/50',
              st.state === 'stopped' && 'bg-destructive',
              st.state === 'todo' && 'bg-muted',
            )}
          />
        ))}
      </div>
      {next && at?.state !== 'stopped' && <span className="text-muted-foreground text-xs">Sonraki: {next.label}</span>}
    </div>
  );
}

export function DossierSteps({ dossier }: { dossier: DossierDetail }) {
  const steps = stepsOf(dossier);
  const current = steps.findIndex((s) => s.state === 'current' || s.state === 'stopped');
  return (
    <>
    <CompactSteps steps={steps} current={current} />
    <Stepper
      value={current >= 0 ? current + 1 : steps.length + 1}
      indicators={{ completed: <Check className="size-3.5" /> }}
      aria-label="Dosyanın akışı"
      className="hidden md:block"
    >
      <StepperNav className="gap-0 overflow-x-auto">
        {steps.map((st, i) => (
          <StepperItem key={st.label} step={i + 1} completed={st.state === 'done'} className="relative min-w-28">
            <StepperTrigger asChild tabIndex={-1}>
              <div className="flex cursor-default items-center gap-2.5">
                <StepperIndicator className={cn('size-7', st.state === 'stopped' && 'bg-destructive text-white', st.state === 'todo' && 'bg-muted text-muted-foreground')}>
                  {st.state === 'stopped' ? <X className="size-3.5" /> : st.state === 'done' ? <Check className="size-3.5" /> : i + 1}
                </StepperIndicator>
                <StepperTitle className={cn('text-sm whitespace-nowrap', st.state === 'todo' && 'text-muted-foreground font-normal', st.state === 'stopped' && 'text-destructive')}>
                  {st.label}
                </StepperTitle>
              </div>
            </StepperTrigger>
            {i < steps.length - 1 && <StepperSeparator className="group-data-[state=completed]/step:bg-primary mx-3 h-0.5 min-w-6 flex-1" />}
          </StepperItem>
        ))}
      </StepperNav>
    </Stepper>
    </>
  );
}
