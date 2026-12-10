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
                <fieldset className="rounded-3xl border border-[#DDE1EC] bg-white p-5">
                    <legend className="px-1 font-semibold">Daily goal (rounds)</legend>
                    <div className="mt-1 flex gap-3">
                        {goals.map((goal) => (
                            <label
                                key={goal}
                                className={`flex min-h-12 flex-1 cursor-pointer items-center justify-center rounded-xl border-2 text-lg font-semibold ${
                                    form.data.daily_goal_rounds === goal
                                        ? 'border-[#2B4EFF] bg-[#E6EAFB]'
                                        : 'border-[#DDE1EC]'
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
                        <p role="alert" className="mt-2 text-sm text-[#B8125F]">
                            {errors.daily_goal_rounds}
                        </p>
                    )}
                </fieldset>

                <label className="block font-semibold">
                    Target level
                    <input
                        className="mt-1 min-h-12 w-full rounded-xl border border-[#DDE1EC] bg-white px-4 text-base font-normal"
                        value={form.data.target_level}
                        placeholder="Eiken Pre-2"
                        onChange={(e) => form.setData('target_level', e.target.value)}
                    />
                    {errors.target_level && (
                        <span role="alert" className="mt-1 block text-sm font-normal text-[#B8125F]">
                            {errors.target_level}
                        </span>
                    )}
                </label>

                <label className="block font-semibold">
                    Exam date
                    <input
                        type="date"
                        className="mt-1 min-h-12 w-full rounded-xl border border-[#DDE1EC] bg-white px-4 text-base font-normal"
                        value={form.data.exam_date}
                        onChange={(e) => form.setData('exam_date', e.target.value)}
                    />
                    {errors.exam_date && (
                        <span role="alert" className="mt-1 block text-sm font-normal text-[#B8125F]">
                            {errors.exam_date}
                        </span>
                    )}
                </label>

                <button
                    type="submit"
                    disabled={form.processing}
                    className="min-h-14 rounded-2xl bg-[#2B4EFF] text-lg font-semibold text-white disabled:opacity-60"
                >
                    Save
                </button>
                <Link href="/" className="flex min-h-11 items-center justify-center underline">
                    Back to Home
                </Link>
            </form>
        </StudentShell>
    );
}
