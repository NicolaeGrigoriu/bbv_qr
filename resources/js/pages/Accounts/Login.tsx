import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

export default function Login() {
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/login', { onFinish: () => form.reset('password') });
    }

    return (
        <div className="flex min-h-screen items-center justify-center bg-stone-50 px-6 text-stone-900">
            <Head title="Log in" />

            <form
                onSubmit={submit}
                className="w-full max-w-sm space-y-5 rounded-xl border border-stone-200 bg-white p-8 shadow-sm"
            >
                <div>
                    <h1 className="text-xl font-semibold">Log in</h1>
                    <p className="mt-1 text-sm text-stone-500">Sign in to manage your QR codes.</p>
                </div>

                <label className="block">
                    <span className="text-sm font-medium">Email</span>
                    <input
                        type="email"
                        name="email"
                        autoComplete="username"
                        autoFocus
                        required
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        className="mt-1 block w-full rounded-md border border-stone-300 px-3 py-2 focus:border-stone-900 focus:outline-none"
                    />
                    {form.errors.email && <span className="mt-1 block text-sm text-red-600">{form.errors.email}</span>}
                </label>

                <label className="block">
                    <span className="text-sm font-medium">Password</span>
                    <input
                        type="password"
                        name="password"
                        autoComplete="current-password"
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                        className="mt-1 block w-full rounded-md border border-stone-300 px-3 py-2 focus:border-stone-900 focus:outline-none"
                    />
                    {form.errors.password && (
                        <span className="mt-1 block text-sm text-red-600">{form.errors.password}</span>
                    )}
                </label>

                <label className="flex items-center gap-2 text-sm">
                    <input
                        type="checkbox"
                        name="remember"
                        checked={form.data.remember}
                        onChange={(event) => form.setData('remember', event.target.checked)}
                    />
                    Remember me
                </label>

                <button
                    type="submit"
                    disabled={form.processing}
                    className="w-full rounded-md bg-stone-900 px-4 py-2 font-medium text-white hover:bg-stone-700 disabled:opacity-50"
                >
                    Log in
                </button>
            </form>
        </div>
    );
}
