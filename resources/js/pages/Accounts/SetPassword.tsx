import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

interface Props {
    token: string;
    name: string;
    email: string;
}

export default function SetPassword({ token, name, email }: Props) {
    const form = useForm({ password: '', password_confirmation: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put(`/invitations/${token}`, { onError: () => form.reset() });
    }

    return (
        <div className="flex min-h-screen items-center justify-center bg-stone-50 px-6 text-stone-900">
            <Head title="Set your password" />

            <form
                onSubmit={submit}
                className="w-full max-w-sm space-y-5 rounded-xl border border-stone-200 bg-white p-8 shadow-sm"
            >
                <div>
                    <h1 className="text-xl font-semibold">Welcome, {name}</h1>
                    <p className="mt-1 text-sm text-stone-500">Choose a password to finish setting up your account.</p>
                </div>

                <label className="block">
                    <span className="text-sm font-medium">Email</span>
                    <input
                        type="email"
                        name="email"
                        autoComplete="username"
                        readOnly
                        value={email}
                        className="mt-1 block w-full rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-stone-600"
                    />
                </label>

                <PasswordField
                    label="New password"
                    name="password"
                    value={form.data.password}
                    error={form.errors.password}
                    onChange={(value) => form.setData('password', value)}
                    autoFocus
                />
                <PasswordField
                    label="Confirm password"
                    name="password_confirmation"
                    value={form.data.password_confirmation}
                    error={form.errors.password_confirmation}
                    onChange={(value) => form.setData('password_confirmation', value)}
                />

                <button
                    type="submit"
                    disabled={form.processing}
                    className="w-full rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-700 disabled:opacity-50"
                >
                    Set password
                </button>
            </form>
        </div>
    );
}

export function PasswordField({
    label,
    name,
    value,
    error,
    onChange,
    autoComplete = 'new-password',
    autoFocus = false,
}: {
    label: string;
    name: string;
    value: string;
    error?: string;
    onChange: (value: string) => void;
    autoComplete?: string;
    autoFocus?: boolean;
}) {
    return (
        <label className="block">
            <span className="text-sm font-medium">{label}</span>
            <input
                type="password"
                name={name}
                autoComplete={autoComplete}
                autoFocus={autoFocus}
                required
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className="mt-1 block w-full rounded-md border border-stone-300 px-3 py-2 focus:border-stone-900 focus:outline-none"
            />
            {error && <span className="mt-1 block text-sm text-red-600">{error}</span>}
        </label>
    );
}
