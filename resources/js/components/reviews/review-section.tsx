import { Form, router, usePage } from '@inertiajs/react';
import { CircleCheckIcon } from 'lucide-react';
import { useState } from 'react';

import { RatingInput } from '@/components/reviews/rating-input';
import { Stars } from '@/components/reviews/stars';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import { formatDate } from '@/lib/dates';
import type { FlashData, RatingSummary, Review } from '@/types';

interface ReviewSectionProps {
    slug: string;
    reviews: Review[];
    rating: RatingSummary;
    myReview: { rating: number; body: string } | null;
    canReview: boolean;
}

export function ReviewSection({ slug, reviews, rating, myReview, canReview }: ReviewSectionProps) {
    const flash = usePage().flash as FlashData;

    return (
        <section className="mt-16 flex flex-col gap-6" aria-labelledby="reviews">
            <div className="flex flex-wrap items-baseline gap-3">
                <h2 id="reviews" className="text-2xl font-semibold tracking-tight">
                    Reviews
                </h2>
                {rating.average !== null && (
                    <span className="flex items-center gap-2 text-sm text-muted-foreground">
                        <Stars rating={rating.average} />
                        {rating.average.toFixed(1)} · {rating.count} {rating.count === 1 ? 'review' : 'reviews'}
                    </span>
                )}
            </div>

            {typeof flash?.success === 'string' && (
                <Alert>
                    <CircleCheckIcon />
                    <AlertDescription>{flash.success}</AlertDescription>
                </Alert>
            )}

            {myReview && <MyReview slug={slug} review={myReview} />}
            {canReview && <ReviewForm slug={slug} />}

            {reviews.length === 0 ? (
                <p className="text-muted-foreground">
                    No reviews yet. Customers can review a keyboard once their order has shipped.
                </p>
            ) : (
                <ul className="flex flex-col divide-y">
                    {reviews.map((review) => (
                        <li key={review.id} className="flex flex-col gap-2 py-5 first:pt-0">
                            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                                <Stars rating={review.rating} />
                                <span className="font-medium">{review.author}</span>
                                <span className="text-sm text-muted-foreground">{formatDate(review.created_at)}</span>
                            </div>
                            <p className="whitespace-pre-line text-pretty">{review.body}</p>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}

function MyReview({ slug, review }: { slug: string; review: { rating: number; body: string } }) {
    const [editing, setEditing] = useState(false);

    if (editing) {
        return <ReviewForm slug={slug} review={review} onDone={() => setEditing(false)} />;
    }

    return (
        <Card>
            <CardHeader>
                <CardTitle className="flex items-center gap-3">
                    Your review <Stars rating={review.rating} />
                </CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
                <p className="whitespace-pre-line text-pretty">{review.body}</p>
                <div className="flex gap-2">
                    <Button variant="outline" onClick={() => setEditing(true)}>
                        Edit
                    </Button>
                    <Button
                        variant="ghost"
                        onClick={() => router.delete(`/products/${slug}/review`, { preserveScroll: true })}
                    >
                        Delete
                    </Button>
                </div>
            </CardContent>
        </Card>
    );
}

interface ReviewFormProps {
    slug: string;
    /** The review being edited; leave out to write a new one. */
    review?: { rating: number; body: string };
    onDone?: () => void;
}

function ReviewForm({ slug, review, onDone }: ReviewFormProps) {
    return (
        <Card>
            <CardHeader>
                <CardTitle>{review ? 'Edit your review' : 'Review this keyboard'}</CardTitle>
            </CardHeader>
            <CardContent>
                <Form
                    action={`/products/${slug}/review`}
                    method={review ? 'put' : 'post'}
                    options={{ preserveScroll: true }}
                    onSuccess={onDone}
                >
                    {({ errors, processing }) => (
                        <FieldGroup className="max-w-xl">
                            <Field data-invalid={errors.rating ? true : undefined}>
                                <FieldLabel>Rating</FieldLabel>
                                <RatingInput defaultValue={review?.rating} invalid={Boolean(errors.rating)} />
                                <FieldError errors={[{ message: errors.rating }]} />
                            </Field>

                            <Field data-invalid={errors.body ? true : undefined}>
                                <FieldLabel htmlFor="body">Your review</FieldLabel>
                                <Textarea
                                    id="body"
                                    name="body"
                                    rows={4}
                                    maxLength={2000}
                                    defaultValue={review?.body}
                                    placeholder="How does it type? How's the build?"
                                    required
                                    aria-invalid={errors.body ? true : undefined}
                                />
                                <FieldError errors={[{ message: errors.body }]} />
                            </Field>

                            <Field orientation="horizontal">
                                <Button type="submit" disabled={processing}>
                                    {processing && <Spinner />}
                                    {review ? 'Save review' : 'Post review'}
                                </Button>
                                {onDone && (
                                    <Button type="button" variant="ghost" onClick={onDone}>
                                        Cancel
                                    </Button>
                                )}
                            </Field>
                        </FieldGroup>
                    )}
                </Form>
            </CardContent>
        </Card>
    );
}
