import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function GuestLayout({ title, children }: { title: string; children: ReactNode }) {
    const { name, status } = usePage().props;

    return (
        <>
            <Head title={title} />

            <div className="flex min-h-screen flex-col items-center justify-center gap-6 bg-canvas p-6 text-ink">
                <Link href="/" className="text-lg font-semibold">
                    {name}
                </Link>

                <main className="flex w-full max-w-sm flex-col gap-6 rounded-lg border border-line bg-surface p-6">
                    <h1 className="text-base font-medium">{title}</h1>
                    {status && (
                        <p role="status" className="text-sm text-muted">
                            {status}
                        </p>
                    )}
                    {children}
                </main>
            </div>
        </>
    );
}
