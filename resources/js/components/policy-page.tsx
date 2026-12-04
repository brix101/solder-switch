import { SiteLayout } from '@/layouts/site-layout';

interface PolicyPageProps {
    title: string;
    /** Such as "4 December 2026": when the text last changed. */
    updated: string;
    children: React.ReactNode;
}

/** A policy page: title, last-updated date and readable text. */
export function PolicyPage({ title, updated, children }: PolicyPageProps) {
    return (
        <SiteLayout title={title}>
            <article className="mx-auto flex max-w-2xl flex-col gap-8 px-6 py-16">
                <header className="flex flex-col gap-2">
                    <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                    <p className="text-sm text-muted-foreground">Last updated {updated}</p>
                </header>
                <div className="flex flex-col gap-8 leading-relaxed text-muted-foreground [&_a]:text-foreground [&_a]:underline [&_a]:underline-offset-4 [&_h2]:mb-3 [&_h2]:text-lg [&_h2]:font-semibold [&_h2]:text-foreground [&_li]:ml-5 [&_li]:list-disc [&_p+p]:mt-3 [&_strong]:text-foreground [&_ul]:mt-3 [&_ul]:flex [&_ul]:flex-col [&_ul]:gap-2">
                    {children}
                </div>
            </article>
        </SiteLayout>
    );
}

/** A mailto link to the shop's contact address. */
export function ContactLink({ email }: { email: string }) {
    return <a href={`mailto:${email}`}>{email}</a>;
}
