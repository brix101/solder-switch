import type { ShippingAddress as Address } from '@/types';

/** A postal address, laid out as on a label. */
export function ShippingAddress({ address }: { address: Address }) {
    return (
        <address className="flex flex-col not-italic">
            <span className="font-medium text-foreground">{address.name}</span>
            <span>{address.line1}</span>
            {address.line2 && <span>{address.line2}</span>}
            <span>
                {address.city}, {address.state} {address.postal_code}
            </span>
            <span>{address.country}</span>
        </address>
    );
}
