import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '@/layouts/AppLayout';
import { PasswordField } from '@/pages/Accounts/SetPassword';

export default function EditPassword() {
    const form = useForm({ current_password: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/account/password', { onFinish: () => form.reset() });
    }

    return (
        <AppLayout>
            <Head title="Change password" />

            <form
                onSubmit={submit}
                className="mx-auto max-w-xl space-y-5 rounded-xl border border-stone-200 bg-white p-8"
            >
                <div>
                    <h1 className="text-xl font-semibold">Change password</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        You'll stay logged in here; other devices will be logged out.
                    </p>
                </div>

                <PasswordField
                    label="Current password"
                    name="current_password"
                    autoComplete="current-password"
                    value={form.data.current_password}
                    error={form.errors.current_password}
                    onChange={(value) => form.setData('current_password', value)}
                    autoFocus
                />
                <PasswordField
                    label="New password"
                    name="password"
                    value={form.data.password}
                    error={form.errors.password}
                    onChange={(value) => form.setData('password', value)}
                />
                <PasswordField
                    label="Confirm new password"
                    name="password_confirmation"
                    value={form.data.password_confirmation}
                    error={form.errors.password_confirmation}
                    onChange={(value) => form.setData('password_confirmation', value)}
                />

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
                        Update password
                    </button>
                </div>
            </form>
        </AppLayout>
    );
}
