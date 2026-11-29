// After a dossier changes: its page, the lists and the overviews that count it are asked again.
import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

export function useDossierChanged(id: string) {
  const client = useQueryClient();
  return useCallback(
    () =>
      Promise.all([
        client.invalidateQueries({ queryKey: ['dossier', id] }),
        client.invalidateQueries({ queryKey: ['org'] }),
        client.invalidateQueries({ queryKey: ['pro'] }),
        client.invalidateQueries({ queryKey: ['me'] }),
      ]),
    [client, id],
  );
}
