import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import StudentShell from '../components/StudentShell';
import type { Boss, Today } from '../lib/api';
import { recordProgress } from '../lib/cards';
import { usePhotoUrl } from '../lib/usePhoto';

function Ring({ done, goal }: { done: number; goal: number }) {
    const r = 34;
    const c = 2 * Math.PI * r;
    const share = Math.min(done / goal, 1);
    return (
        <svg width="84" height="84" viewBox="0 0 84 84" role="img" aria-label={`${done} of ${goal} rounds done today`}>
            <circle cx="42" cy="42" r={r} fill="none" stroke="rgba(255,255,255,.3)" strokeWidth="8" />
            <circle
                cx="42"
                cy="42"
                r={r}
                fill="none"
                stroke="#fff"
                strokeWidth="8"
                strokeLinecap="round"
                strokeDasharray={`${c * share} ${c}`}
                transform="rotate(-90 42 42)"
                className="transition-[stroke-dasharray] duration-700 ease-out motion-reduce:transition-none"
            />
            <text x="42" y="49" textAnchor="middle" fontSize="20" fontWeight="700" fill="#fff">
                {done}/{goal}
            </text>
        </svg>
    );
}

function bossText(boss: Boss): string {
    switch (boss.state) {
        case 'ready':
            return `${boss.total} questions from this week’s mistakes.`;
        case 'in_progress':
            return `${boss.answered} of ${boss.total} done.`;
        case 'done':
            return boss.cleared
                ? `Cleared! ${boss.correct} of ${boss.total} right.`
                : `Good try: ${boss.correct} of ${boss.total} right. They will come back.`;
        case 'not_enough':
            return 'Not enough mistakes this week for a boss round. Nice!';
        default:
            return 'Opens on Saturday: a mini-exam built from your own mistakes.';
    }
}

export default function Home({ today }: { today: Today }) {
    const left = today.goal - today.rounds_done;
    const weak = today.weak_topics[0];
    const resuming = today.open_round !== null;
    const background = usePhotoUrl('background');
    const [newCards, setNewCards] = useState(0);

    // Reward cards open on this device only (nothing is sent to the server).
    useEffect(() => {
        const fresh = recordProgress({
            streakDays: today.streak_days,
            bossCleared: today.boss.state === 'done' && today.boss.cleared === true,
        });
        setNewCards(fresh.length);
    }, [today.streak_days, today.boss.state, today.boss.cleared]);

    // With a photo behind the page, every piece of text sits on a solid card (never on the photo itself).
    const onPhoto = background ? 'rounded-3xl bg-white p-4' : '';

    return (
        <StudentShell active="home" backgroundUrl={background}>
            <Head title="Home" />
            <div className={onPhoto}>
                <header className="flex items-center justify-between">
                    <span className="text-2xl font-bold text-brand">eigo</span>
                    {today.streak_days > 0 && (
                        <span className="rounded-full bg-[#FFD3E3] px-4 py-2 text-sm font-semibold">
                            {today.streak_days}-day streak
                        </span>
                    )}
                </header>

                <h1 className="mt-5 text-3xl font-bold">Today’s build</h1>
                <p className="mt-1 text-muted">
                    {left > 0
                        ? `Round ${today.rounds_done + 1} of ${today.goal} · 5 questions · about 2 minutes`
                        : 'Goal reached. Extra rounds are a bonus.'}
                </p>
            </div>

            {newCards > 0 && (
                <Link
                    href="/personalize"
                    className="mt-4 flex min-h-12 items-center justify-between gap-3 rounded-2xl border border-brand bg-brand-soft px-5 font-semibold motion-safe:animate-[card-open_0.5s_ease-out]"
                >
                    <span>{newCards === 1 ? 'A reward card is open!' : `${newCards} reward cards are open!`}</span>
                    <span>See →</span>
                </Link>
            )}

            <section aria-label="Daily goal" className="mt-5 rounded-3xl bg-brand p-5 text-white">
                <div className="flex items-center gap-4">
                    <Ring done={today.rounds_done} goal={today.goal} />
                    <div>
                        <h2 className="text-xl font-bold">Daily goal: {today.goal} rounds</h2>
                        <p>
                            {left > 1 && `${left} more rounds to finish today.`}
                            {left === 1 && 'One more round to finish today.'}
                            {left <= 0 && 'You finished today’s goal.'}
                        </p>
                    </div>
                </div>
                {today.has_questions ? (
                    <Link
                        href="/round"
                        className="mt-4 flex min-h-14 items-center justify-center rounded-2xl bg-white text-lg font-semibold text-ink"
                    >
                        {resuming ? 'Continue round' : 'Start next round'}
                    </Link>
                ) : (
                    <p className="mt-4 rounded-2xl bg-white/15 p-3 text-sm">
                        No questions are ready yet. Ask for some to be approved.
                    </p>
                )}
            </section>

            <section aria-label="Weak spot" className="mt-4 rounded-3xl border border-line bg-white p-5">
                {weak ? (
                    <>
                        <div className="flex items-start justify-between gap-3">
                            <div>
                                <p className="text-sm font-semibold tracking-wide text-muted uppercase">
                                    Weak spot · {weak.percent}%
                                </p>
                                <h2 className="text-xl font-bold">{weak.name}</h2>
                            </div>
                            {!resuming && (
                                <Link
                                    href={`/round?kind=drill&topic=${weak.topic_id}`}
                                    className="flex min-h-11 min-w-11 items-center justify-end font-semibold text-brand"
                                >
                                    Drill →
                                </Link>
                            )}
                        </div>
                        <div
                            className="mt-3 h-3 rounded-full bg-[#E6E8F5]"
                            role="progressbar"
                            aria-label={`${weak.name} mastery`}
                            aria-valuenow={weak.percent ?? 0}
                            aria-valuemin={0}
                            aria-valuemax={100}
                        >
                            <div className="h-3 rounded-full bg-[#F5538A]" style={{ width: `${weak.percent ?? 0}%` }} />
                        </div>
                    </>
                ) : (
                    <p className="text-muted">Finish a few rounds and your weak spots will show up here.</p>
                )}
            </section>

            <section aria-label="Boss round and review" className="mt-4 rounded-3xl border border-line bg-white p-5">
                <div className="flex items-center justify-between gap-3">
                    <div>
                        <h2 className="text-xl font-bold">Saturday boss round</h2>
                        <p className="text-muted">{bossText(today.boss)}</p>
                        {(today.boss.state === 'ready' || today.boss.state === 'in_progress') && (
                            <Link
                                href="/round?kind=boss"
                                className="mt-2 flex min-h-12 items-center font-semibold text-brand underline"
                            >
                                {today.boss.state === 'ready' ? 'Start the boss round' : 'Continue the boss round'}
                            </Link>
                        )}
                    </div>
                    <Link
                        href="/review"
                        className="flex min-h-12 shrink-0 items-center rounded-xl border-2 border-brand px-4 font-semibold text-brand"
                    >
                        {today.due_reviews} to review
                    </Link>
                </div>
            </section>

            <Link
                href="/summary"
                className="mt-4 flex min-h-14 items-center justify-between gap-3 rounded-2xl border border-line bg-white px-5"
            >
                <span className="font-semibold">This week</span>
                <span className="text-muted">See your week →</span>
            </Link>

            <Link
                href="/settings"
                className={`mt-4 flex min-h-14 items-center justify-between gap-3 rounded-2xl border-2 border-dashed border-[#B9BED0] px-5 ${
                    background ? 'bg-white' : ''
                }`}
            >
                <span className="font-semibold">{today.target_level || 'Set your target level'} · grammar</span>
                <span className="text-muted">{today.exam_date ? `Exam: ${today.exam_date}` : 'Add exam date'}</span>
            </Link>

            <div
                className={`mt-6 flex items-center justify-between text-sm ${background ? 'rounded-2xl bg-white px-4' : ''}`}
            >
                <Link href="/personalize" className="flex min-h-11 items-center underline">
                    Photos
                </Link>
                <Link href="/settings" className="flex min-h-11 items-center underline">
                    Settings
                </Link>
                <button type="button" className="min-h-11 underline" onClick={() => router.post('/logout')}>
                    Sign out
                </button>
            </div>
        </StudentShell>
    );
}
