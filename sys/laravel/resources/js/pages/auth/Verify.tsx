import { Head, Link, router, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import Shell from '../../components/Shell';

type Props = { email: string };

export default function Verify({ email }: Props) {
    const { data, setData, post, processing, errors } = useForm({ code: '' });
    const status = (usePage().props as { status?: string | null }).status;

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/login/verify');
    }

    function resend() {
        router.post('/login/verify/resend');
    }

    return (
        <Shell>
            <Head title="Enter your code" />
            <h1 className="mt-10 mb-3 text-3xl font-bold">Enter your code</h1>
            <p className="mb-6 text-base">
                We sent a 6-digit code to <span className="font-semibold">{email}</span>. It works once and lasts 10
                minutes.
            </p>

            {status && (
                <p role="status" className="mb-4 text-sm font-medium">
                    {status}
                </p>
            )}

            <form onSubmit={submit} className="flex flex-col gap-5" noValidate>
                <div className="flex flex-col gap-1.5">
                    <label htmlFor="code" className="text-sm font-medium">
                        6-digit code
                    </label>
                    <input
                        id="code"
                        name="code"
                        type="text"
                        inputMode="numeric"
                        autoComplete="one-time-code"
                        pattern="[0-9]*"
                        maxLength={12}
                        autoFocus
                        value={data.code}
                        onChange={(e) => setData('code', e.target.value)}
                        aria-invalid={errors.code ? true : undefined}
                        aria-describedby={errors.code ? 'code-error' : undefined}
                        className="min-h-12 rounded-lg border border-muted bg-white px-3 text-center text-2xl tracking-widest"
                    />
                </div>

                {errors.code && (
                    <p id="code-error" role="alert" className="text-sm text-pink-ink">
                        <span aria-hidden="true">⚠ </span>
                        {errors.code}
                    </p>
                )}

                <button
                    type="submit"
                    disabled={processing}
                    className="min-h-12 rounded-lg bg-brand px-4 text-base font-semibold text-white disabled:opacity-60"
                >
                    {processing ? 'Checking…' : 'Sign in'}
                </button>
            </form>

            <div className="mt-6 flex flex-col gap-3">
                <button
                    type="button"
                    onClick={resend}
                    className="min-h-12 rounded-lg border border-muted bg-white px-4 text-base font-medium"
                >
                    Send a new code
                </button>
                <Link href="/login" className="flex min-h-12 items-center justify-center text-base underline">
                    Start over (back to sign in)
                </Link>
            </div>
        </Shell>
    );
}
