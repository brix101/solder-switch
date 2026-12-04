import { Link } from '@inertiajs/react';

import { ContactLink, PolicyPage } from '@/components/policy-page';
import { formatPrice } from '@/lib/money';

interface Props {
    /** The flat rate per order, in cents. */
    rate: number;
    contactEmail: string;
}

export default function Shipping({ rate, contactEmail }: Props) {
    return (
        <PolicyPage title="Shipping" updated="4 December 2026">
            <section>
                <h2>Where we ship</h2>
                <p>
                    We ship to addresses in the <strong>United States</strong> only for now. Checkout asks for your
                    address and only accepts US ones.
                </p>
            </section>

            <section>
                <h2>What it costs</h2>
                <p>
                    {rate > 0 ? (
                        <>
                            Shipping is a flat <strong>{formatPrice(rate)}</strong> per order, however many keyboards
                            are in it.
                        </>
                    ) : (
                        <>
                            Shipping is <strong>free</strong> on every order.
                        </>
                    )}{' '}
                    You see it in your cart and at checkout before you pay.
                </p>
            </section>

            <section>
                <h2>When it ships</h2>
                <p>
                    Every keyboard is built, tested key by key and packed by hand, so each order takes a little time.
                    When yours is on its way, we email you a tracking number. You can also follow it on your{' '}
                    <Link href="/orders">orders page</Link> if you checked out while logged in.
                </p>
            </section>

            <section>
                <h2>Wrong address or a lost parcel</h2>
                <p>
                    If you spot a mistake in your address, email us straight away at{' '}
                    <ContactLink email={contactEmail} /> with your order number: we can change it until the order ships.
                    If your tracking hasn't moved for a week, or the parcel arrives damaged, let us know and we'll sort
                    it out with the carrier.
                </p>
            </section>
        </PolicyPage>
    );
}
