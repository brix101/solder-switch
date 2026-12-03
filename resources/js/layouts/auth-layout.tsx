import { Head, Link } from '@inertiajs/react';
import { KeyboardIcon } from 'lucide-react';

interface AuthLayoutProps {
    title: string;
    children: React.ReactNode;
}

export function AuthLayout({ title, children }: AuthLayoutProps) {
    return (
        <>
            <Head title={title} />

            <div className="flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6 md:p-10">
                <div className="flex w-full max-w-sm flex-col gap-6">
                    <Link href="/" className="flex items-center gap-2 self-center font-semibold">
                        <span className="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground">
                            <KeyboardIcon className="size-4" aria-hidden="true" />
                        </span>
                        Solder &amp; Switch
                    </Link>

                    {children}
                </div>
            </div>
        </>
    );
}
