import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage();
    const { name, status, auth } = page.props;
    const notice = page.flash.toast ?? status;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-canvas text-ink">
                <header className="border-b border-line bg-surface">
                    <div className="mx-auto flex max-w-3xl items-center justify-between gap-4 px-6 py-3">
                        <Link href="/bookmarks" className="font-semibold">
                            {name}
                        </Link>

                        <div className="flex items-center gap-4 text-sm">
                            <span className="text-muted">{auth.user?.name}</span>
                            <Link href="/logout" method="post" as="button" className="cursor-pointer hover:underline">
                                ログアウト
                            </Link>
                        </div>
                    </div>
                </header>

                <main className="mx-auto flex max-w-3xl flex-col gap-6 px-6 py-8">
                    {notice && (
                        <p role="status" className="rounded-md border border-line bg-surface px-4 py-2 text-sm">
                            {notice}
                        </p>
                    )}
                    {children}
                </main>
            </div>
        </>
    );
}
