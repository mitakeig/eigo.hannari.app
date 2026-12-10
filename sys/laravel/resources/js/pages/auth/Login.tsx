import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import Shell from '../../components/Shell';

export default function Login() {
    const { data, setData, post, processing, errors } = useForm({ login_name: '', password: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/login');
    }

    return (
        <Shell>
            <Head title="Sign in" />
            <h1 className="mt-10 mb-8 text-3xl font-bold">eigo</h1>

            <form onSubmit={submit} className="flex flex-col gap-5" noValidate>
                <div className="flex flex-col gap-1.5">
                    <label htmlFor="login_name" className="text-sm font-medium">
                        Login name
                    </label>
                    <input
                        id="login_name"
                        name="login_name"
                        type="text"
                        autoComplete="username"
                        autoCapitalize="none"
                        autoCorrect="off"
                        value={data.login_name}
                        onChange={(e) => setData('login_name', e.target.value)}
                        aria-invalid={errors.login_name ? true : undefined}
                        aria-describedby={errors.login_name ? 'login-error' : undefined}
                        className="min-h-12 rounded-lg border border-[#DDE1EC] bg-white px-3 text-base"
                    />
                </div>

                <div className="flex flex-col gap-1.5">
                    <label htmlFor="password" className="text-sm font-medium">
                        Password
                    </label>
                    <input
                        id="password"
                        name="password"
                        type="password"
                        autoComplete="current-password"
                        value={data.password}
                        onChange={(e) => setData('password', e.target.value)}
                        aria-invalid={errors.password ? true : undefined}
                        className="min-h-12 rounded-lg border border-[#DDE1EC] bg-white px-3 text-base"
                    />
                    {errors.password && <p className="text-sm text-[#B8125F]">{errors.password}</p>}
                </div>

                {errors.login_name && (
                    <p id="login-error" role="alert" className="text-sm text-[#B8125F]">
                        {errors.login_name}
                    </p>
                )}

                <button
                    type="submit"
                    disabled={processing}
                    className="min-h-12 rounded-lg bg-[#2B4EFF] px-4 text-base font-semibold text-white disabled:opacity-60"
                >
                    {processing ? 'Signing in…' : 'Sign in'}
                </button>
            </form>
        </Shell>
    );
}
