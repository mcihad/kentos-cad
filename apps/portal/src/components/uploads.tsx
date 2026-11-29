// Files on their way to the cloud (docs/api/README.md §6.1), shown as rows with their progress: ready, sent so far,
// checked on the server, then added, or the server's reason it was refused. What the upload is given to (a dossier's
// package, a project's attachments) is the caller's.
import { X } from 'lucide-react';
import { useState } from 'react';
import { phaseText, sendFile } from '@/api/files';
import type { UploadView } from '@/api/types';
import { Progress } from '@/components/ui/progress';
import { messageOf } from '@/lib/errors';

export type Sending = { key: string; name: string; done: number; total: number; text: string; failed?: string; finished?: boolean };

/** Sends files one after another and hands each received upload to `take`; `onAdded` once, with how many were taken. */
export function useUploads(take: (upload: UploadView, file: File) => Promise<unknown>, onAdded: (added: number) => unknown) {
  const [sending, setSending] = useState<Sending[]>([]);
  const update = (key: string, patch: Partial<Sending>) => setSending((all) => all.map((s) => (s.key === key ? { ...s, ...patch } : s)));
  const send = async (files: File[]) => {
    let added = 0;
    for (const file of files) {
      const key = `${file.name}-${file.size}-${Date.now()}-${Math.random()}`;
      setSending((all) => [...all, { key, name: file.name, done: 0, total: file.size, text: 'hazırlanıyor' }]);
      try {
        const up = await sendFile(file, (done, total, phase) => update(key, { done, total, text: phaseText(done, total, phase) }));
        await take(up, file);
        update(key, { done: file.size, text: 'eklendi', finished: true });
        added += 1;
      } catch (e) {
        update(key, { failed: messageOf(e) });
      }
    }
    if (added) {
      await onAdded(added);
      window.setTimeout(() => setSending((all) => all.filter((s) => !s.finished)), 1200);
    }
  };
  const dismiss = (key: string) => setSending((all) => all.filter((x) => x.key !== key));
  return { sending, send, dismiss };
}

export function UploadList({ sending, onDismiss }: { sending: Sending[]; onDismiss: (key: string) => void }) {
  if (!sending.length) return null;
  return (
    <ul className="flex w-full max-w-xl flex-col gap-2 text-left">
      {sending.map((s) => (
        <li key={s.key} className="bg-background rounded-lg border px-3 py-2">
          <div className="flex items-center justify-between gap-2 text-xs">
            <span className="truncate font-medium">{s.name}</span>
            {s.failed ? (
              <button type="button" aria-label="Kapat" onClick={() => onDismiss(s.key)}>
                <X className="size-3.5" />
              </button>
            ) : (
              <span className="text-muted-foreground">{s.text}</span>
            )}
          </div>
          {s.failed ? <p className="text-destructive mt-1 text-xs">{s.failed}</p> : <Progress value={s.total ? (s.done / s.total) * 100 : 0} className="mt-2 h-1.5" />}
        </li>
      ))}
    </ul>
  );
}
