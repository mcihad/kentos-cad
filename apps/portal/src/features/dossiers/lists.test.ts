// What a dossier list asks the server for (docs/adr/9000 §5) and the list a dossier belongs to: the address's search
// becomes the query; the professional's side sees its drafts among the open; a dossier names its reader's list.
import { describe, expect, it } from 'vitest';
import { listOf } from '@/features/dossier/search';
import { CLOSED, OPEN, askOf, listSearch } from './list-search';

describe('dossier lists', () => {
  it('reads the links people kept', () => {
    expect(listSearch.parse({ liste: 'acik', bana: 1, sayfa: 2 })).toEqual({ liste: 'acik', bana: true, sayfa: 2 });
    expect(listSearch.parse({ liste: 'yok', bana: '0', boyut: 5 })).toEqual({ liste: undefined, bana: undefined, boyut: undefined });
  });

  it('asks for the page and the list', () => {
    expect(askOf('application', { liste: 'acik', sayfa: 3, boyut: 50 }, 'sira')).toEqual({
      direction: 'application',
      status: OPEN.join(','),
      q: undefined,
      mine: undefined,
      awaiting: undefined,
      archived: undefined,
      limit: 50,
      offset: 100,
    });
    expect(askOf('transfer', { ara: '  412 ada ', bana: true }, 'sira')).toMatchObject({ q: '412 ada', mine: true, awaiting: true, limit: 25, offset: 0 });
    expect(askOf('transfer', { liste: 'kapanan' }, 'sira').status).toBe(CLOSED.join(','));
    expect(askOf('application', { liste: 'arsiv' }, 'acik')).toMatchObject({ archived: true, status: undefined });
  });

  it('counts the drafts among the open on the professional side only', () => {
    expect(askOf('application', { liste: 'acik' }, 'acik', true).status?.split(',')[0]).toBe('draft');
    expect(askOf('application', { liste: 'acik' }, 'acik').status).not.toContain('draft');
  });

  it('names the list a dossier belongs to', () => {
    expect(listOf('municipality', 'application', 'ornek')).toEqual({ label: 'Gelen başvurular', href: '/kurum/ornek/basvurular' });
    expect(listOf('municipality', 'transfer', 'ornek')).toEqual({ label: 'Proje aktarımları', href: '/kurum/ornek/aktarimlar' });
    expect(listOf('office', 'transfer', 'buro')).toEqual({ label: 'Aktarılan işler', href: '/kurum/buro/isler' });
    expect(listOf('professional', 'application')).toEqual({ label: 'Başvurularım', href: '/mesleki/basvurular' });
  });
});
