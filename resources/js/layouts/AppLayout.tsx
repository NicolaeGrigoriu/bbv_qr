import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '@/types/accounts';

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const user = page.props.auth.user;
    const { toast } = page.flash;

    return (
        <div className="min-h-screen bg-stone-50 text-stone-900">
            <header className="border-b border-stone-200 bg-white">
                <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-4">
                    <Link href="/profile" className="text-lg font-semibold tracking-tight">
                        {page.props.name}
                    </Link>
                    {user && (
                        <div className="flex items-center gap-4 text-sm">
                            <span className="hidden text-stone-500 sm:inline">{user.email}</span>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="rounded-md border border-stone-300 px-3 py-1.5 font-medium hover:bg-stone-100"
                            >
                                Log out
                            </Link>
                        </div>
                    )}
                </div>
            </header>

            <main className="mx-auto max-w-5xl px-6 py-8">
                {typeof toast === 'string' && (
                    <div
                        role="status"
                        className="mb-6 rounded-md border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
                    >
                        {toast}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
