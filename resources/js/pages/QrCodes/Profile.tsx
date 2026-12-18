import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '@/layouts/AppLayout';
import type { SharedProps } from '@/types/accounts';
import type { QrCode } from '@/types/qr-codes';

export default function Profile({ qrCodes }: { qrCodes: QrCode[] }) {
    const user = usePage<SharedProps>().props.auth.user;

    return (
        <AppLayout>
            <Head title="Profile" />

            <div className="flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold">{user?.name}</h1>
                    <p className="text-sm text-stone-500">{user?.email}</p>
                    <Link
                        href="/account/password"
                        className="mt-1 inline-block text-sm text-stone-600 underline-offset-2 hover:underline"
                    >
                        Change password
                    </Link>
                </div>
                <Link
                    href="/qr-codes/create"
                    className="rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-700"
                >
                    Create QR
                </Link>
            </div>

            <TelegramPanel connected={user?.telegram_chat_id != null} />

            <h2 className="mt-10 mb-4 text-lg font-semibold">Your QR codes</h2>

            {qrCodes.length === 0 ? (
                <p className="rounded-xl border border-dashed border-stone-300 p-10 text-center text-stone-500">
                    You haven't created any QR codes yet.
                </p>
            ) : (
                <ul className="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                    {qrCodes.map((qrCode) => (
                        <QrCodeCard key={qrCode.id} qrCode={qrCode} />
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}

function QrCodeCard({ qrCode }: { qrCode: QrCode }) {
    const [saving, setSaving] = useState(false);
    const [copied, setCopied] = useState(false);
    const imagePath = `/qr-codes/${qrCode.id}/image`;

    function setVisibility(isPublic: boolean) {
        router.put(
            `/qr-codes/${qrCode.id}/visibility`,
            { is_public: isPublic },
            { preserveScroll: true, onStart: () => setSaving(true), onFinish: () => setSaving(false) },
        );
    }

    async function copyImageLink() {
        await navigator.clipboard.writeText(`${window.location.origin}${imagePath}`);
        setCopied(true);
        window.setTimeout(() => setCopied(false), 2000);
    }

    function destroy() {
        if (window.confirm(`Delete the QR code for ${qrCode.url}?`)) {
            router.delete(`/qr-codes/${qrCode.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="flex flex-col rounded-xl border border-stone-200 bg-white p-4">
            <div className="flex justify-end">
                <span
                    className={
                        qrCode.is_public
                            ? 'rounded-full bg-emerald-100 px-2 py-0.5 text-xs font-medium text-emerald-800'
                            : 'rounded-full bg-stone-100 px-2 py-0.5 text-xs font-medium text-stone-600'
                    }
                >
                    {qrCode.is_public ? 'Public' : 'Private'}
                </span>
            </div>
            <img src={imagePath} alt={`QR code for ${qrCode.url}`} className="mx-auto aspect-square w-full max-w-56" />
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
                <p className="mt-1 text-xs text-stone-400">{new Date(qrCode.created_at).toLocaleDateString()}</p>
            </div>
            <div className="mt-3 flex items-center justify-between gap-2 text-sm">
                <label className="flex items-center gap-2" title="Anyone with the image link can see this QR code">
                    <input
                        type="checkbox"
                        checked={qrCode.is_public}
                        disabled={saving}
                        onChange={(event) => setVisibility(event.target.checked)}
                    />
                    Public
                </label>
                {qrCode.is_public && (
                    <button
                        type="button"
                        onClick={() => void copyImageLink()}
                        className="text-stone-600 hover:underline"
                    >
                        {copied ? 'Copied' : 'Copy image link'}
                    </button>
                )}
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
                    onClick={destroy}
                    className="rounded-md border border-red-200 px-3 py-1.5 font-medium text-red-700 hover:bg-red-50"
                >
                    Delete
                </button>
            </div>
        </li>
    );
}

function TelegramPanel({ connected }: { connected: boolean }) {
    return (
        <section className="mt-8 flex flex-wrap items-center justify-between gap-4 rounded-xl border border-stone-200 bg-white px-5 py-4">
            <div>
                <h2 className="font-semibold">Telegram bot</h2>
                <p className="text-sm text-stone-500">
                    {connected
                        ? 'Connected. Send a link to the bot to get a QR code.'
                        : 'Create QR codes by sending links to the bot in Telegram.'}
                </p>
            </div>
            {connected ? (
                <button
                    type="button"
                    onClick={() => router.delete('/telegram/link', { preserveScroll: true })}
                    className="rounded-md border border-stone-300 px-4 py-2 text-sm font-medium hover:bg-stone-100"
                >
                    Disconnect
                </button>
            ) : (
                <button
                    type="button"
                    onClick={() => router.post('/telegram/link')}
                    className="rounded-md bg-sky-600 px-4 py-2 text-sm font-medium text-white hover:bg-sky-500"
                >
                    Connect Telegram
                </button>
            )}
        </section>
    );
}
