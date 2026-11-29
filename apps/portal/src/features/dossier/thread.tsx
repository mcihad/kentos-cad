// A dossier's conversation and timeline on its page (docs/adr/9000 §6): the two sides' messages (a deficiency list and
// a decision's reason marked as such) with their attachments, the box to write one, and every step in a sentence.
import { CircleAlert, History, MessagesSquare, Paperclip, Send, Stamp, X } from 'lucide-react';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { dossier as api } from '@/api/portal';
import type { DossierDetail, DossierFileView } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { Badge } from '@/components/reui/badge';
import { Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator, TimelineTitle } from '@/components/reui/timeline';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import { messageOf } from '@/lib/errors';
import { bytes, initials, moment } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useDossierChanged } from './use-dossier';

const KIND: Record<string, { label: string; icon: typeof CircleAlert; tone: 'warning-light' | 'info-light' }> = {
  deficiency: { label: 'Eksik ve yanlışlar', icon: CircleAlert, tone: 'warning-light' },
  decision: { label: 'Karar gerekçesi', icon: Stamp, tone: 'info-light' },
};

function Attachment({ dossier, file }: { dossier: DossierDetail; file: DossierFileView }) {
  return (
    <a
      href={api.fileUrl(dossier.summary.id, file.id)}
      download={file.name}
      title={`${file.name}, ${bytes(file.size)}`}
      className="bg-background hover:bg-muted inline-flex max-w-full items-center gap-1.5 rounded-md border px-2 py-1 text-xs transition-colors"
    >
      <Paperclip className="size-3.5 shrink-0" />
      <span className="truncate">{file.name}</span>
    </a>
  );
}

function Composer({ dossier }: { dossier: DossierDetail }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [text, setText] = useState('');
  const [files, setFiles] = useState<DossierFileView[]>([]);
  const [busy, setBusy] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const attach = async (list: File[]) => {
    for (const file of list) {
      try {
        const up = await api.upload(dossier.summary.id, file, null, 'attachment');
        setFiles((f) => [...f, up]);
      } catch (e) {
        toast.error(`${file.name}: ${messageOf(e)}`);
      }
    }
  };
  const send = async () => {
    if (!text.trim()) return;
    setBusy(true);
    try {
      await api.message(dossier.summary.id, text, files.map((f) => f.id));
      setText('');
      setFiles([]);
      await changed();
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="border-t p-4">
      <div className="focus-within:ring-ring/50 focus-within:border-ring rounded-xl border transition-shadow focus-within:ring-[3px]">
        <Textarea
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) void send();
          }}
          rows={3}
          placeholder={dossier.side === 'municipality' ? 'Meslek mensubuna yazın…' : 'Belediyeye yazın…'}
          aria-label="İleti"
          className="resize-none border-0 shadow-none focus-visible:ring-0"
        />
        {files.length > 0 && (
          <div className="flex flex-wrap gap-1.5 px-3 pb-2">
            {files.map((f) => (
              <span key={f.id} className="bg-muted inline-flex items-center gap-1.5 rounded-md px-2 py-1 text-xs">
                <Paperclip className="size-3.5" />
                {f.name}
                <button
                  type="button"
                  aria-label={`${f.name} ekini çıkar`}
                  onClick={async () => {
                    await api.removeFile(dossier.summary.id, f.id).catch(() => undefined);
                    setFiles((all) => all.filter((x) => x.id !== f.id));
                  }}
                >
                  <X className="size-3" />
                </button>
              </span>
            ))}
          </div>
        )}
        <div className="flex items-center justify-between gap-2 border-t px-2 py-1.5">
          <Button variant="ghost" size="sm" onClick={() => input.current?.click()}>
            <Paperclip /> Dosya ekle
          </Button>
          <div className="flex items-center gap-2">
            <span className="text-muted-foreground hidden text-xs sm:inline">Ctrl + Enter ile gönderin</span>
            <Button size="sm" disabled={busy || !text.trim()} onClick={() => void send()}>
              {busy ? <Spinner /> : <Send />} Gönder
            </Button>
          </div>
        </div>
      </div>
      <input
        ref={input}
        type="file"
        multiple
        hidden
        onChange={(e) => {
          void attach(Array.from(e.target.files ?? []));
          e.target.value = '';
        }}
      />
    </div>
  );
}

export function Thread({ dossier }: { dossier: DossierDetail }) {
  const d = dossier;
  const note = d.canMessage ? null : d.summary.status === 'draft' ? 'Gönderilince açılır.' : 'Dosya kapandı.';
  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b py-4 [.border-b]:pb-4">
        <CardTitle className="flex items-center justify-between text-base">
          Yazışma
          {note && <span className="text-muted-foreground text-xs font-normal">{note}</span>}
        </CardTitle>
      </CardHeader>
      <CardContent className="p-0">
        {d.messages.length ? (
          <ol className="flex flex-col gap-5 p-4 md:p-5">
            {d.messages.map((m) => {
              const mine = m.side === d.side;
              const kind = KIND[m.kind];
              const KindIcon = kind?.icon;
              return (
                <li key={m.id} className={cn('flex gap-3', mine && 'flex-row-reverse')}>
                  <Avatar className="size-8">
                    <AvatarFallback className={cn('text-xs font-semibold', m.side === 'municipality' ? 'bg-primary/10 text-primary' : 'bg-muted')}>
                      {initials(m.authorName)}
                    </AvatarFallback>
                  </Avatar>
                  <article className={cn('flex max-w-[85%] min-w-0 flex-col gap-1.5', mine && 'items-end')}>
                    <div className={cn('text-muted-foreground flex flex-wrap items-center gap-x-2 text-xs', mine && 'justify-end')}>
                      <span className="text-foreground font-medium">{m.authorName}</span>
                      <span>{m.side === 'municipality' ? d.organization.name : 'Meslek mensubu'}</span>
                      <span>{moment(m.at)}</span>
                    </div>
                    <div
                      className={cn(
                        'rounded-2xl border px-4 py-3 text-sm whitespace-pre-wrap',
                        mine ? 'bg-primary/[0.06] border-primary/15 rounded-tr-sm' : 'bg-card rounded-tl-sm',
                        m.kind === 'deficiency' && 'border-warning/30 bg-warning/5',
                      )}
                    >
                      {kind && KindIcon && (
                        <Badge variant={kind.tone} radius="full" className="mb-2 gap-1">
                          <KindIcon /> {kind.label}
                        </Badge>
                      )}
                      <div>{m.body}</div>
                    </div>
                    {m.attachments.length > 0 && (
                      <div className={cn('flex flex-wrap gap-1.5', mine && 'justify-end')}>
                        {m.attachments.map((f) => (
                          <Attachment key={f.id} dossier={d} file={f} />
                        ))}
                      </div>
                    )}
                  </article>
                </li>
              );
            })}
          </ol>
        ) : (
          <ListEmpty
            icon={MessagesSquare}
            title="Henüz ileti yok"
            description={d.canMessage ? 'Karşı tarafa soru sorun ya da bilgi verin; iletiler dosyanın kaydında kalır.' : 'Dosya gönderildikten sonra iki taraf burada yazışır.'}
          />
        )}
        {d.canMessage && <Composer dossier={d} />}
      </CardContent>
    </Card>
  );
}

export function DossierHistory({ dossier }: { dossier: DossierDetail }) {
  const events = [...dossier.events].reverse();
  return (
    <Card className="gap-0 py-0">
      <CardHeader className="border-b py-4 [.border-b]:pb-4">
        <CardTitle className="text-base">Geçmiş</CardTitle>
      </CardHeader>
      <CardContent className="p-5">
        {events.length ? (
          <Timeline defaultValue={events.length}>
            {events.map((e, i) => (
              <TimelineItem key={e.id} step={i + 1} className="group-data-[orientation=vertical]/timeline:ms-10">
                <TimelineHeader>
                  <TimelineSeparator className="group-data-[orientation=vertical]/timeline:-left-7 group-data-[orientation=vertical]/timeline:h-[calc(100%-1.5rem-0.25rem)] group-data-[orientation=vertical]/timeline:translate-y-6.5" />
                  <TimelineDate>{moment(e.at)}</TimelineDate>
                  <TimelineTitle className="text-sm font-medium">{e.text}</TimelineTitle>
                  <TimelineIndicator
                    className={cn(
                      'flex size-6 items-center justify-center border-none group-data-[orientation=vertical]/timeline:-left-7',
                      e.side === 'municipality' ? 'bg-primary/10 text-primary' : 'bg-muted text-muted-foreground',
                    )}
                  >
                    <span className="text-[10px] font-semibold">{initials(e.actorName)}</span>
                  </TimelineIndicator>
                </TimelineHeader>
                <TimelineContent className="text-xs">{e.side === 'municipality' ? dossier.organization.name : 'Meslek mensubu'}</TimelineContent>
              </TimelineItem>
            ))}
          </Timeline>
        ) : (
          <ListEmpty icon={History} title="Kayıt yok" description="Dosyanın her adımı burada tarihiyle görünür." />
        )}
      </CardContent>
    </Card>
  );
}
