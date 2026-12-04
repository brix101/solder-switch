/** "4 Dec 2026", in the visitor's own locale. */
export function formatDate(value: string): string {
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(new Date(value));
}
