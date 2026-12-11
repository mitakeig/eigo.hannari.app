import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import StudentShell from '../components/StudentShell';

interface Props {
    settings: { daily_goal_rounds: number; target_level: string; exam_date: string | null };
    goals: number[];
}

export default function Settings({ settings, goals }: Props) {
    const form = useForm({
        daily_goal_rounds: settings.daily_goal_rounds,
        target_level: settings.target_level,
        exam_date: settings.exam_date ?? '',
    });
    const errors = form.errors as Record<string, string | undefined>;

    function save(event: FormEvent) {
        event.preventDefault();
        form.transform((data) => ({ ...data, exam_date: data.exam_date || null }));
        form.put('/settings');
    }

    return (
        <StudentShell>
            <Head title="Settings" />
            <h1 className="text-3xl font-bold">Settings</h1>

            <form onSubmit={save} className="mt-5 flex flex-col gap-5" noValidate>
                <fieldset className="rounded-3xl border border-line bg-white p-5">
                    <legend className="px-1 font-semibold">Daily goal (rounds)</legend>
                    <div className="mt-1 flex gap-3">
                        {goals.map((goal) => (
                            <label
                                key={goal}
                                className={`flex min-h-12 flex-1 cursor-pointer items-center justify-center rounded-xl border-2 text-lg font-semibold ${
                                    form.data.daily_goal_rounds === goal ? 'border-brand bg-brand-soft' : 'border-muted'
                                }`}
                            >
                                <input
                                    type="radio"
                                    name="goal"
                                    className="sr-only"
                                    checked={form.data.daily_goal_rounds === goal}
                                    onChange={() => form.setData('daily_goal_rounds', goal)}
                                />
                                {goal}
                            </label>
                        ))}
                    </div>
                    {errors.daily_goal_rounds && (
                        <p role="alert" className="mt-2 text-sm text-pink-ink">
                            {errors.daily_goal_rounds}
                        </p>
                    )}
                </fieldset>

                <label className="block font-semibold">
                    Target level
                    <input
                        className="mt-1 min-h-12 w-full rounded-xl border border-muted bg-white px-4 text-base font-normal"
                        value={form.data.target_level}
                        placeholder="Eiken Pre-2"
                        onChange={(e) => form.setData('target_level', e.target.value)}
                    />
                    {errors.target_level && (
                        <span role="alert" className="mt-1 block text-sm font-normal text-pink-ink">
                            {errors.target_level}
                        </span>
                    )}
                </label>

                <label className="block font-semibold">
                    Exam date
                    <input
                        type="date"
                        className="mt-1 min-h-12 w-full rounded-xl border border-muted bg-white px-4 text-base font-normal"
                        value={form.data.exam_date}
                        onChange={(e) => form.setData('exam_date', e.target.value)}
                    />
                    {errors.exam_date && (
                        <span role="alert" className="mt-1 block text-sm font-normal text-pink-ink">
                            {errors.exam_date}
                        </span>
                    )}
                </label>

                <button
                    type="submit"
                    disabled={form.processing}
                    className="min-h-14 rounded-2xl bg-brand text-lg font-semibold text-white disabled:opacity-60"
                >
                    Save
                </button>
                <Link href="/" className="flex min-h-11 items-center justify-center underline">
                    Back to Home
                </Link>
            </form>

            <Link
                href="/personalize"
                className="mt-6 flex min-h-14 items-center justify-between gap-3 rounded-2xl border border-line bg-white px-5"
            >
                <span className="font-semibold">Photos and reward cards</span>
                <span className="text-muted">Stay on this phone →</span>
            </Link>

            <section aria-labelledby="install-title" className="mt-6 rounded-3xl border border-line bg-white p-5">
                <h2 id="install-title" className="text-xl font-bold">
                    Add to Home Screen
                </h2>
                <p className="mt-1 text-muted">Open eigo like an app, full screen, from your Home Screen.</p>
                <h3 className="mt-4 font-semibold">iPhone (Safari)</h3>
                <ol className="mt-1 list-decimal space-y-1 pl-6">
                    <li>Open this site in Safari (not inside another app).</li>
                    <li>Tap the Share button (the square with an arrow) at the bottom.</li>
                    <li>Scroll down and tap “Add to Home Screen”.</li>
                    <li>Tap “Add”. The eigo icon appears on your Home Screen.</li>
                </ol>
                <h3 className="mt-4 font-semibold">Android (Chrome)</h3>
                <ol className="mt-1 list-decimal space-y-1 pl-6">
                    <li>Tap the ⋮ menu at the top right.</li>
                    <li>Tap “Install app” or “Add to Home screen”.</li>
                </ol>
                <p className="mt-4 text-muted">
                    Questions need an internet connection. Offline, the app only shows a notice.
                </p>
            </section>
        </StudentShell>
    );
}
