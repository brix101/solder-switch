import { Head, Link } from '@inertiajs/react';
import { ArrowRightIcon, CpuIcon, KeyboardIcon, PackageCheckIcon, ScanSearchIcon, WrenchIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { buttonVariants } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';

interface Props {
    loggedIn: boolean;
}

const builds = [
    {
        name: 'Split 42',
        layout: 'Column-staggered split, 42 keys',
        description: 'A compact split for touch typists. Thumb clusters, hot-swap sockets, low-profile case.',
    },
    {
        name: 'Trackball Split',
        layout: 'Split with a built-in trackball',
        description: 'Keep your hands on the keys. An optical sensor PCB in the right half replaces the mouse.',
    },
    {
        name: 'Sixty-Five',
        layout: '65% with arrows',
        description: 'A familiar layout in a small footprint. Hot-swap, so you can try switches without soldering.',
    },
];

const steps = [
    {
        icon: CpuIcon,
        title: 'Designed',
        description: 'Every board starts as a PCB designed in-house, routed and checked before it is ordered.',
    },
    {
        icon: WrenchIcon,
        title: 'Soldered by hand',
        description: 'Diodes, sockets and controllers are soldered and inspected one joint at a time.',
    },
    {
        icon: ScanSearchIcon,
        title: 'Tested key by key',
        description: 'Each key is pressed and checked on the finished board before it leaves the bench.',
    },
    {
        icon: PackageCheckIcon,
        title: 'Packed and shipped',
        description: 'Boxed with spare parts and a short guide, so it is ready to use out of the box.',
    },
];

export default function Home({ loggedIn }: Props) {
    return (
        <>
            <Head title="Handmade keyboards" />

            <div className="min-h-screen bg-background text-foreground">
                <SiteHeader loggedIn={loggedIn} />

                <main>
                    <Hero />
                    <Builds />
                    <Process />
                    <CallToAction />
                </main>

                <SiteFooter />
            </div>
        </>
    );
}

function SiteHeader({ loggedIn }: Props) {
    return (
        <header className="sticky top-0 z-10 border-b bg-background/80 backdrop-blur">
            <div className="mx-auto flex h-14 max-w-6xl items-center gap-6 px-6">
                <Link href="/" className="flex items-center gap-2 font-semibold">
                    <KeyboardIcon className="size-5" aria-hidden="true" />
                    Solder &amp; Switch
                </Link>

                <nav className="hidden items-center gap-5 text-sm text-muted-foreground sm:flex">
                    <a href="#builds" className="transition-colors hover:text-foreground">
                        Builds
                    </a>
                    <a href="#process" className="transition-colors hover:text-foreground">
                        How they're made
                    </a>
                </nav>

                <div className="ml-auto">
                    {loggedIn ? (
                        <Link href="/dashboard" className={buttonVariants({ variant: 'outline', size: 'sm' })}>
                            Dashboard
                        </Link>
                    ) : (
                        <Link href="/login" className={buttonVariants({ variant: 'outline', size: 'sm' })}>
                            Log in
                        </Link>
                    )}
                </div>
            </div>
        </header>
    );
}

function Hero() {
    return (
        <section className="mx-auto grid max-w-6xl items-center gap-12 px-6 py-20 md:grid-cols-2 md:py-28">
            <div className="flex flex-col items-start gap-6">
                <Badge variant="secondary">Handmade in small batches</Badge>

                <h1 className="text-4xl font-semibold tracking-tight text-balance sm:text-5xl">
                    Keyboards, soldered by hand.
                </h1>

                <p className="max-w-md text-lg text-pretty text-muted-foreground">
                    Custom mechanical keyboards, from PCB to keycap. Designed, built and tested one at a time.
                </p>

                <div className="flex flex-wrap gap-3">
                    <a href="#builds" className={buttonVariants({ size: 'lg' })}>
                        See the builds
                        <ArrowRightIcon data-icon="inline-end" />
                    </a>
                    <a href="#process" className={buttonVariants({ variant: 'outline', size: 'lg' })}>
                        How they're made
                    </a>
                </div>
            </div>

            <KeyboardIllustration />
        </section>
    );
}

/** A decorative keyboard drawn with plain divs, so the page needs no images. */
function KeyboardIllustration() {
    const rows = [12, 12, 11, 10];

    return (
        <div aria-hidden="true" className="rounded-3xl border bg-muted/50 p-4 shadow-sm sm:p-6">
            <div className="flex flex-col gap-1.5 sm:gap-2">
                {rows.map((keys, row) => (
                    <div key={row} className="flex justify-center gap-1.5 sm:gap-2">
                        {Array.from({ length: keys }, (_, key) => (
                            <div
                                key={key}
                                className="aspect-square w-[7%] rounded-md border border-b-4 bg-background"
                            />
                        ))}
                    </div>
                ))}
                <div className="flex justify-center gap-1.5 sm:gap-2">
                    <div className="h-auto w-[15%] rounded-md border border-b-4 bg-background" />
                    <div className="aspect-[6/1] w-[45%] rounded-md border border-b-4 bg-background" />
                    <div className="h-auto w-[15%] rounded-md border border-b-4 bg-primary" />
                </div>
            </div>
        </div>
    );
}

function Builds() {
    return (
        <section id="builds" className="scroll-mt-14 border-t bg-muted/30">
            <div className="mx-auto max-w-6xl px-6 py-20">
                <SectionHeading
                    title="The first batch"
                    description="Three boards are on the bench now. Each one will be available in small numbers."
                />

                <div className="mt-10 grid gap-6 md:grid-cols-3">
                    {builds.map((build) => (
                        <Card key={build.name}>
                            <CardHeader>
                                <CardTitle>{build.name}</CardTitle>
                                <CardDescription>{build.layout}</CardDescription>
                            </CardHeader>
                            <CardContent className="text-sm text-muted-foreground">{build.description}</CardContent>
                            <CardFooter>
                                <Badge variant="outline">Coming soon</Badge>
                            </CardFooter>
                        </Card>
                    ))}
                </div>
            </div>
        </section>
    );
}

function Process() {
    return (
        <section id="process" className="mx-auto max-w-6xl scroll-mt-14 px-6 py-20">
            <SectionHeading
                title="How they're made"
                description="No assembly line. One person, one bench, and a soldering iron."
            />

            <ol className="mt-10 grid gap-8 sm:grid-cols-2 lg:grid-cols-4">
                {steps.map((step, index) => (
                    <li key={step.title} className="flex flex-col gap-3">
                        <div className="flex items-center gap-3">
                            <span className="flex size-9 items-center justify-center rounded-full border bg-muted">
                                <step.icon className="size-4" aria-hidden="true" />
                            </span>
                            <span className="text-sm text-muted-foreground">Step {index + 1}</span>
                        </div>
                        <h3 className="font-medium">{step.title}</h3>
                        <p className="text-sm text-muted-foreground">{step.description}</p>
                    </li>
                ))}
            </ol>
        </section>
    );
}

function CallToAction() {
    return (
        <section className="mx-auto max-w-6xl px-6 pb-20">
            <div className="flex flex-col items-start gap-6 rounded-3xl bg-primary px-8 py-12 text-primary-foreground sm:flex-row sm:items-center sm:justify-between">
                <div className="flex flex-col gap-2">
                    <h2 className="text-2xl font-semibold tracking-tight">The shop opens soon</h2>
                    <p className="text-primary-foreground/80">
                        The first boards are being built now. Check back for the launch.
                    </p>
                </div>
                <a href="#builds" className={buttonVariants({ variant: 'secondary', size: 'lg' })}>
                    See the builds
                </a>
            </div>
        </section>
    );
}

function SiteFooter() {
    return (
        <footer className="border-t">
            <div className="mx-auto flex max-w-6xl flex-col gap-4 px-6 py-8 text-sm text-muted-foreground sm:flex-row sm:items-center">
                <span className="flex items-center gap-2 font-medium text-foreground">
                    <KeyboardIcon className="size-4" aria-hidden="true" />
                    Solder &amp; Switch
                </span>
                <Separator orientation="vertical" className="hidden h-4 sm:block" />
                <span>Handmade keyboards</span>
                <span className="sm:ml-auto">© {new Date().getFullYear()} Solder &amp; Switch</span>
            </div>
        </footer>
    );
}

function SectionHeading({ title, description }: { title: string; description: string }) {
    return (
        <div className="flex max-w-2xl flex-col gap-3">
            <h2 className="text-3xl font-semibold tracking-tight">{title}</h2>
            <p className="text-muted-foreground">{description}</p>
        </div>
    );
}
