import { Form } from '@inertiajs/react';
import { XIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { formatPrice } from '@/lib/money';
import type { CartSummary } from '@/types';

/** The discount line of the cart summary: the applied code with a remove button, or a field to enter one. */
export function DiscountCodeForm({ cart }: { cart: CartSummary }) {
    if (cart.discount) {
        return (
            <div className="flex items-center justify-between text-muted-foreground">
                <span className="flex items-center gap-1">
                    {cart.discount.code} · {cart.discount.label}
                    <Form action="/cart/discount" method="delete" options={{ preserveScroll: true }}>
                        {({ processing }) => (
                            <Button
                                type="submit"
                                variant="ghost"
                                size="icon-xs"
                                disabled={processing}
                                aria-label={`Remove ${cart.discount?.code}`}
                            >
                                <XIcon />
                            </Button>
                        )}
                    </Form>
                </span>
                <span className="tabular-nums">−{formatPrice(cart.discount.amount)}</span>
            </div>
        );
    }

    return (
        <Form action="/cart/discount" method="post" options={{ preserveScroll: true }} resetOnSuccess>
            {({ errors, processing }) => (
                <Field data-invalid={errors.code ? true : undefined}>
                    <div className="flex gap-2">
                        <Input
                            name="code"
                            placeholder="Discount code"
                            aria-label="Discount code"
                            autoComplete="off"
                            className="uppercase placeholder:normal-case"
                            required
                            aria-invalid={errors.code ? true : undefined}
                        />
                        <Button type="submit" variant="outline" disabled={processing}>
                            {processing && <Spinner />}
                            Apply
                        </Button>
                    </div>
                    <FieldError errors={[{ message: errors.code }]} />
                </Field>
            )}
        </Form>
    );
}
