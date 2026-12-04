import { ContactLink, PolicyPage } from '@/components/policy-page';

interface Props {
    contactEmail: string;
}

export default function Returns({ contactEmail }: Props) {
    return (
        <PolicyPage title="Returns and refunds" updated="4 December 2026">
            <section>
                <h2>30 days to change your mind</h2>
                <p>
                    You can return a keyboard within <strong>30 days of delivery</strong> for a full refund of its
                    price, as long as it's <strong>unused</strong> and in its original condition, with everything that
                    came in the box.
                </p>
            </section>

            <section>
                <h2>How to return</h2>
                <ul>
                    <li>
                        Email <ContactLink email={contactEmail} /> with your order number and what you'd like to return.
                    </li>
                    <li>We reply with the return address.</li>
                    <li>
                        Pack it well and send it back with tracking. Return postage is yours to pay, unless the keyboard
                        arrived faulty or wasn't what you ordered.
                    </li>
                </ul>
            </section>

            <section>
                <h2>Refunds</h2>
                <p>
                    Once the keyboard is back and we've checked it, we refund it to the card you paid with. Your bank
                    may take a few days to show it. The original shipping fee is refunded only if the keyboard arrived
                    faulty or wasn't what you ordered.
                </p>
            </section>

            <section>
                <h2>Faulty or damaged</h2>
                <p>
                    If a key doesn't work or something arrived damaged, email us with photos within 30 days of delivery.
                    We'll repair it, replace it or refund it, and cover the postage both ways.
                </p>
            </section>
        </PolicyPage>
    );
}
