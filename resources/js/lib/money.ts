const dollars = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' });

/** Formats whole cents as money: `formatPrice(12999)` is `"$129.99"`. */
export function formatPrice(cents: number): string {
    return dollars.format(cents / 100);
}
