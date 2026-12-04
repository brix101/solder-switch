import { Link } from '@inertiajs/react';

import { ContactLink, PolicyPage } from '@/components/policy-page';

interface Props {
    contactEmail: string;
}

export default function Privacy({ contactEmail }: Props) {
    return (
        <PolicyPage title="Privacy policy" updated="4 December 2026">
            <section>
                <h2>What we collect</h2>
                <ul>
                    <li>
                        <strong>Your account:</strong> your name, your email address and your password. The password is
                        stored only as a one-way hash, so no one can read it, not even us.
                    </li>
                    <li>
                        <strong>Sign in with Google:</strong> if you use it, Google tells us your name, your email
                        address and an ID for your Google account. We never see your Google password.
                    </li>
                    <li>
                        <strong>Your orders:</strong> what you bought, what you paid, your email address, your shipping
                        address and the tracking number.
                    </li>
                    <li>
                        <strong>Reviews:</strong> your rating and what you wrote. Reviews are public and show your first
                        name and last initial only, such as "Ada L.".
                    </li>
                </ul>
            </section>

            <section>
                <h2>Payments</h2>
                <p>
                    You pay on Stripe's secure page. Stripe handles your card details; we never see or store your card
                    number. Stripe's own <a href="https://stripe.com/privacy">privacy policy</a> covers what it keeps.
                </p>
            </section>

            <section>
                <h2>Who else sees it</h2>
                <p>We never sell your information. We share only what each service needs to do its job:</p>
                <ul>
                    <li>Stripe, to take your payment and your shipping address.</li>
                    <li>Our email provider, to send the emails below.</li>
                    <li>The company that hosts the shop, its database and its product photos.</li>
                    <li>The carrier, which gets your name and address on the shipping label.</li>
                </ul>
            </section>

            <section>
                <h2>Emails</h2>
                <p>
                    We only email you about your account and your orders: confirming your email address, resetting your
                    password, confirming an order and telling you when it ships. No newsletters or marketing.
                </p>
            </section>

            <section>
                <h2>Cookies</h2>
                <p>
                    We use only the cookies the shop needs to work: one that keeps you logged in and remembers your
                    cart, and a security token that protects forms. Your light or dark mode choice stays in your
                    browser. There are no analytics or advertising cookies.
                </p>
            </section>

            <section>
                <h2>How long we keep it</h2>
                <p>
                    We keep your account until you ask us to delete it. We keep order records for as long as tax and
                    accounting rules require, even after an account is deleted.
                </p>
            </section>

            <section>
                <h2>Your choices</h2>
                <p>
                    You can change your name and email, and connect or disconnect Google, in your{' '}
                    <Link href="/account">account settings</Link>. To get a copy of your information, correct it or
                    delete your account, email <ContactLink email={contactEmail} />.
                </p>
            </section>
        </PolicyPage>
    );
}
