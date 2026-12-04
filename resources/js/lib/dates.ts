/** "4 Dec 2026", in the visitor's own locale. */
export function formatDate(value: string): string {
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(new Date(value));
}

/** A calendar date such as `2026-12-31`, shown as is: no time zone can move it to the day before. */
export function formatDay(value: string): string {
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(value));
}
