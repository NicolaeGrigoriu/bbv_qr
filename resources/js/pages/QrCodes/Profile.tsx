import { Head, Link, router, usePage } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { SharedProps } from '@/types/accounts';
import type { QrCode } from '@/types/qr-codes';

export default function Profile({ qrCodes }: { qrCodes: QrCode[] }) {
    const user = usePage<SharedProps>().props.auth.user;

    function destroy(qrCode: QrCode) {
        if (window.confirm(`Delete the QR code for ${qrCode.url}?`)) {
            router.delete(`/qr-codes/${qrCode.id}`, { preserveScroll: true });
        }
    }

    return (
        <AppLayout>
            <Head title="Profile" />

            <div className="flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">{user?.name}</h1>
                    <p className="text-sm text-stone-500">{user?.email}</p>
                </div>
                <Link
                    href="/qr-codes/create"
                    className="rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-700"
                >
                    Create QR
                </Link>
            </div>

            <h2 className="mt-10 mb-4 text-lg font-semibold">Your QR codes</h2>

            {qrCodes.length === 0 ? (
                <p className="rounded-xl border border-dashed border-stone-300 p-10 text-center text-stone-500">
                    You haven't created any QR codes yet.
                </p>
            ) : (
                <ul className="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                    {qrCodes.map((qrCode) => (
                        <li key={qrCode.id} className="flex flex-col rounded-xl border border-stone-200 bg-white p-4">
                            <img
                                src={`/qr-codes/${qrCode.id}/image`}
                                alt={`QR code for ${qrCode.url}`}
                                className="mx-auto aspect-square w-full max-w-56"
                            />
                            <div className="mt-3 min-w-0 flex-1">
                                {qrCode.label && <p className="truncate font-medium">{qrCode.label}</p>}
                                <a
                                    href={qrCode.url}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    title={qrCode.url}
                                    className="block truncate text-sm text-stone-600 underline-offset-2 hover:underline"
                                >
                                    {qrCode.url}
                                </a>
                                <p className="mt-1 text-xs text-stone-400">
                                    {new Date(qrCode.created_at).toLocaleDateString()}
                                </p>
                            </div>
                            <div className="mt-4 flex gap-2 text-sm">
                                <a
                                    href={`/qr-codes/${qrCode.id}/download`}
                                    className="flex-1 rounded-md border border-stone-300 px-3 py-1.5 text-center font-medium hover:bg-stone-100"
                                >
                                    Download PNG
                                </a>
                                <button
                                    type="button"
                                    onClick={() => destroy(qrCode)}
                                    className="rounded-md border border-red-200 px-3 py-1.5 font-medium text-red-700 hover:bg-red-50"
                                >
                                    Delete
                                </button>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
