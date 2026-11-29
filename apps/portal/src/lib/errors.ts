// Why a page cannot be shown: the server's refusal (ApiError, with its Turkish sentence) or the portal's own (the
// person is not a member of the organisation the address names).
import { ApiError } from '@/api/client';

/** A page the person may not open, with the sentence that says why. */
export class AccessError extends Error {
  readonly title: string;

  constructor(title: string, message: string) {
    super(message);
    this.title = title;
  }
}

/** The sentence an error is shown with. */
export function messageOf(e: unknown): string {
  if (e instanceof Error) return e.message;
  return String(e);
}

export function isUnauthorized(e: unknown): boolean {
  return e instanceof ApiError && e.status === 401;
}

/** A field's error from the server (its `path`), for the form that sent it. */
export function fieldOf(e: unknown): string | null {
  return e instanceof ApiError ? e.path : null;
}
