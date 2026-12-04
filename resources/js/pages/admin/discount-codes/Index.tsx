import { Form, router } from '@inertiajs/react';
import { TicketPercentIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Spinner } from '@/components/ui/spinner';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/admin-layout';
import { formatDay } from '@/lib/dates';

interface DiscountCodeRow {
    id: number;
    code: string;
    /** Such as "10% off". */
    label: string;
    /** The last day it works, such as `2026-12-31`; `null` never expires. */
    expiresOn: string | null;
    expired: boolean;
    /** Paid orders that used it. */
    uses: number;
}

export default function AdminDiscountCodes({ codes }: { codes: DiscountCodeRow[] }) {
    return (
        <AdminLayout title="Discount codes" breadcrumbs={[{ title: 'Discount codes' }]}>
            <div className="grid gap-6 lg:grid-cols-[1fr_20rem] lg:items-start">
                {codes.length === 0 ? (
                    <Card className="flex flex-col items-center gap-3 p-10 text-center">
                        <TicketPercentIcon className="size-8 text-muted-foreground" aria-hidden="true" />
                        <p className="font-medium">No discount codes yet</p>
                        <p className="text-sm text-muted-foreground">Add one, then share it with your customers.</p>
                    </Card>
                ) : (
                    <Card className="py-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Code</TableHead>
                                    <TableHead>Discount</TableHead>
                                    <TableHead>Last day</TableHead>
                                    <TableHead className="text-right">Used</TableHead>
                                    <TableHead className="text-right">
                                        <span className="sr-only">Actions</span>
                                    </TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {codes.map((code) => (
                                    <TableRow key={code.id}>
                                        <TableCell className="font-mono font-medium">{code.code}</TableCell>
                                        <TableCell>{code.label}</TableCell>
                                        <TableCell>
                                            {code.expiresOn ? (
                                                <span className="flex items-center gap-2">
                                                    {formatDay(code.expiresOn)}
                                                    {code.expired && <Badge variant="outline">Expired</Badge>}
                                                </span>
                                            ) : (
                                                <span className="text-muted-foreground">Never expires</span>
                                            )}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">{code.uses}</TableCell>
                                        <TableCell className="text-right">
                                            <DeleteCodeButton code={code} />
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </Card>
                )}

                <NewCodeForm />
            </div>
        </AdminLayout>
    );
}

function NewCodeForm() {
    const [kind, setKind] = useState<'percent' | 'fixed'>('percent');

    return (
        <Card>
            <CardHeader>
                <CardTitle>New code</CardTitle>
                <CardDescription>Customers enter it in their cart.</CardDescription>
            </CardHeader>
            <CardContent>
                <Form
                    action="/admin/discount-codes"
                    method="post"
                    options={{ preserveScroll: true }}
                    // Fixed amounts are typed in dollars and stored in cents.
                    transform={(data) => ({
                        ...data,
                        value: kind === 'fixed' ? Math.round(Number(data.value) * 100) : Number(data.value),
                        expires_on: data.expires_on || null,
                    })}
                    resetOnSuccess
                >
                    {({ errors, processing }) => (
                        <FieldGroup>
                            <Field data-invalid={errors.code ? true : undefined}>
                                <FieldLabel htmlFor="code">Code</FieldLabel>
                                <Input
                                    id="code"
                                    name="code"
                                    placeholder="SPRING-10"
                                    autoComplete="off"
                                    className="font-mono uppercase placeholder:normal-case"
                                    required
                                    aria-invalid={errors.code ? true : undefined}
                                />
                                {errors.code ? (
                                    <FieldError errors={[{ message: errors.code }]} />
                                ) : (
                                    <FieldDescription>Letters, numbers and dashes.</FieldDescription>
                                )}
                            </Field>

                            <Field>
                                <FieldLabel htmlFor="kind">Type</FieldLabel>
                                <NativeSelect
                                    id="kind"
                                    name="kind"
                                    value={kind}
                                    onChange={(event) => setKind(event.target.value as 'percent' | 'fixed')}
                                >
                                    <NativeSelectOption value="percent">Percent off</NativeSelectOption>
                                    <NativeSelectOption value="fixed">Amount off (USD)</NativeSelectOption>
                                </NativeSelect>
                            </Field>

                            <Field data-invalid={errors.value ? true : undefined}>
                                <FieldLabel htmlFor="value">
                                    {kind === 'percent' ? 'Percent' : 'Amount (USD)'}
                                </FieldLabel>
                                <Input
                                    id="value"
                                    name="value"
                                    type="number"
                                    inputMode="decimal"
                                    min={kind === 'percent' ? 1 : 0.01}
                                    max={kind === 'percent' ? 100 : undefined}
                                    step={kind === 'percent' ? 1 : 0.01}
                                    required
                                    aria-invalid={errors.value ? true : undefined}
                                />
                                <FieldError errors={[{ message: errors.value }]} />
                            </Field>

                            <Field data-invalid={errors.expires_on ? true : undefined}>
                                <FieldLabel htmlFor="expires_on">Last day (optional)</FieldLabel>
                                <Input
                                    id="expires_on"
                                    name="expires_on"
                                    type="date"
                                    aria-invalid={errors.expires_on ? true : undefined}
                                />
                                {errors.expires_on ? (
                                    <FieldError errors={[{ message: errors.expires_on }]} />
                                ) : (
                                    <FieldDescription>It stops working after this day (UTC).</FieldDescription>
                                )}
                            </Field>

                            <Field>
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    Add code
                                </Button>
                            </Field>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}

function DeleteCodeButton({ code }: { code: DiscountCodeRow }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger render={<Button variant="ghost" size="icon-sm" aria-label={`Delete ${code.code}`} />}>
                <Trash2Icon />
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Delete {code.code}?</AlertDialogTitle>
                    <AlertDialogDescription>
                        It stops working right away, including in carts that already have it. Orders that used it keep
                        their discount.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                        variant="destructive"
                        onClick={() => router.delete(`/admin/discount-codes/${code.id}`, { preserveScroll: true })}
                    >
                        Delete
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
