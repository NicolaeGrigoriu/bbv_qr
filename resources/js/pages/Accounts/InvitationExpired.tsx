import { Head, Link } from '@inertiajs/react';

export default function InvitationExpired() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-stone-50 px-6 text-stone-900">
            <Head title="Link expired" />

            <div className="w-full max-w-sm space-y-4 rounded-xl border border-stone-200 bg-white p-8 text-center shadow-sm">
                <h1 className="text-xl font-semibold">This link no longer works</h1>
                <p className="text-sm text-stone-500">
                    It has expired or was already used. Ask the person who invited you for a new link.
                </p>
                <Link href="/login" className="inline-block text-sm font-medium underline underline-offset-2">
                    Go to login
                </Link>
            </div>
        </div>
    );
}
