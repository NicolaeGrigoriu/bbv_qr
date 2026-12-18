import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '@/layouts/AppLayout';

export default function Create() {
    const form = useForm({ url: '', label: '', is_public: false });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, url: data.url.trim(), label: data.label.trim() }));
        form.post('/qr-codes');
    }

    return (
        <AppLayout>
            <Head title="Create QR code" />

            <form
                onSubmit={submit}
                className="mx-auto max-w-xl space-y-5 rounded-xl border border-stone-200 bg-white p-8"
            >
                <h1 className="text-xl font-semibold">Create a QR code</h1>

                <label className="block">
                    <span className="text-sm font-medium">URL</span>
                    <input
                        type="url"
                        name="url"
                        placeholder="https://example.com"
                        autoFocus
                        required
                        value={form.data.url}
                        onChange={(event) => form.setData('url', event.target.value)}
                        className="mt-1 block w-full rounded-md border border-stone-300 px-3 py-2 focus:border-stone-900 focus:outline-none"
                    />
                    {form.errors.url && <span className="mt-1 block text-sm text-red-600">{form.errors.url}</span>}
                </label>

                <label className="block">
                    <span className="text-sm font-medium">
                        Label <span className="font-normal text-stone-400">(optional)</span>
                    </span>
                    <input
                        type="text"
                        name="label"
                        maxLength={100}
                        placeholder="e.g. Spring flyer"
                        value={form.data.label}
                        onChange={(event) => form.setData('label', event.target.value)}
                        className="mt-1 block w-full rounded-md border border-stone-300 px-3 py-2 focus:border-stone-900 focus:outline-none"
                    />
                    {form.errors.label && <span className="mt-1 block text-sm text-red-600">{form.errors.label}</span>}
                </label>

                <label className="flex items-start gap-2">
                    <input
                        type="checkbox"
                        name="is_public"
                        checked={form.data.is_public}
                        onChange={(event) => form.setData('is_public', event.target.checked)}
                        className="mt-1"
                    />
                    <span className="text-sm">
                        <span className="font-medium">Public</span>
                        <span className="block text-stone-500">Anyone with the image link can see this QR code.</span>
                    </span>
                </label>

                <div className="flex justify-end gap-3">
                    <Link
                        href="/profile"
                        className="rounded-md border border-stone-300 px-4 py-2 font-medium hover:bg-stone-100"
                    >
                        Cancel
                    </Link>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-700 disabled:opacity-50"
                    >
                        Create
                    </button>
                </div>
            </form>
        </AppLayout>
    );
}
