import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AdminShell from '../components/AdminShell';
import StudentShell from '../components/StudentShell';

interface TopicLine {
    topic_id: number;
    name: string;
    percent: number;
}

interface Week {
    first_date: string;
    last_date: string;
    is_current: boolean;
    days_active: number;
    rounds_done: number;
    goal: number;
    goal_days: number;
    questions: number;
    correct: number;
    percent: number | null;
    change: number | null;
    streak_days: number;
    improved: TopicLine[];
    weak: TopicLine[];
    locked_in: number;
    not_measured: number;
    graduated: number;
    open_reviews: number;
    boss: { correct: number; total: number } | null;
    school_count: number;
    next_step: { kind: 'start' | 'almost' | 'practice' | 'keep_going'; topic: string | null; percent: number | null };
    prev_week: string | null;
    next_week: string | null;
}

interface Props {
    summary: Week;
    viewer: 'student' | 'admin';
    path: string;
}

function nextStepText(step: Week['next_step']): string {
    switch (step.kind) {
        case 'start':
            return 'A first round of 5 questions is a good way to begin the week.';
        case 'almost':
            return `${step.topic} is almost locked in (${step.percent}%). One more round on it could do it.`;
        case 'practice':
            return `Next: a short drill on ${step.topic} (${step.percent}% now).`;
        default:
            return 'Keep your rhythm. A round a day keeps the tower growing.';
    }
}

function Heading({ viewer, children }: { viewer: Props['viewer']; children: ReactNode }) {
    // The admin frame already has the page's h1.
    return viewer === 'student' ? (
        <h1 className="text-3xl font-bold">{children}</h1>
    ) : (
        <h2 className="text-3xl font-bold">{children}</h2>
    );
}

function Card({ label, children, note }: { label: string; children: ReactNode; note?: ReactNode }) {
    return (
        <div className="rounded-3xl border border-line bg-white p-4">
            <p className="text-sm font-semibold tracking-wide text-muted uppercase">{label}</p>
            <p className="mt-1 text-3xl font-bold" data-card={label}>
                {children}
            </p>
            {note && <p className="mt-1 text-sm text-muted">{note}</p>}
        </div>
    );
}

export default function Summary({ summary: s, viewer, path }: Props) {
    const range = `${s.first_date} – ${s.last_date}`;
    const body = (
        <>
            <Head title="Weekly summary" />
            <Heading viewer={viewer}>{s.is_current ? 'This week' : 'Week of ' + s.first_date}</Heading>
            <p className="mt-1 text-muted">{range}</p>
            <p className="mt-1 text-sm text-muted">
                {viewer === 'student'
                    ? 'Your parent can see this same page.'
                    : 'This is the same page the student sees.'}
            </p>

            <nav aria-label="Choose a week" className="mt-3 flex items-center justify-between">
                {s.prev_week ? (
                    <Link href={`${path}?week=${s.prev_week}`} className="flex min-h-11 items-center underline">
                        ← Earlier week
                    </Link>
                ) : (
                    <span />
                )}
                {s.next_week ? (
                    <Link href={`${path}?week=${s.next_week}`} className="flex min-h-11 items-center underline">
                        Later week →
                    </Link>
                ) : (
                    <span />
                )}
            </nav>

            <section aria-label="Next step" className="mt-3 rounded-3xl bg-brand p-5 text-white">
                <h2 className="text-lg font-bold">Next step</h2>
                <p className="mt-1">{nextStepText(s.next_step)}</p>
            </section>

            {s.questions === 0 && (
                <p className="mt-4 rounded-2xl bg-white p-4 text-muted">
                    No questions this week yet. A fresh week is a fresh start.
                </p>
            )}

            <section aria-label="Numbers" className="mt-4 grid grid-cols-2 gap-3">
                <Card label="Days studied">{s.days_active} of 7</Card>
                <Card
                    label="Rounds"
                    note={s.goal > 0 ? `Goal ${s.goal} a day, reached on ${s.goal_days} day(s)` : undefined}
                >
                    {s.rounds_done}
                </Card>
                <Card label="Questions" note={`${s.correct} correct`}>
                    {s.questions}
                </Card>
                <Card
                    label="Accuracy"
                    note={
                        s.change !== null
                            ? `${s.change >= 0 ? '+' : ''}${s.change} points from the week before`
                            : undefined
                    }
                >
                    {s.percent === null ? '–' : `${s.percent}%`}
                </Card>
                <Card label="Streak">{s.streak_days} days</Card>
                <Card label="Reviews graduated" note={`${s.open_reviews} still coming back`}>
                    {s.graduated}
                </Card>
            </section>

            <section aria-label="Topics" className="mt-4 rounded-3xl border border-line bg-white p-5">
                <h2 className="text-xl font-bold">Topics</h2>
                <h3 className="mt-3 font-semibold">Growing this week</h3>
                {s.improved.length > 0 ? (
                    <ul className="mt-1">
                        {s.improved.map((t) => (
                            <li key={t.topic_id}>
                                ▲ {t.name} · {t.percent}%
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="mt-1 text-muted">Nothing to show yet. It needs 5 or more answers in a topic.</p>
                )}
                <h3 className="mt-3 font-semibold">Needs a little more practice</h3>
                {s.weak.length > 0 ? (
                    <ul className="mt-1">
                        {s.weak.map((t) => (
                            <li key={t.topic_id}>
                                {t.name} · {t.percent}%
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="mt-1 text-muted">No topic stands out.</p>
                )}
                <p className="mt-3 text-sm text-muted">
                    {s.locked_in} locked in · {s.not_measured} not measured yet
                </p>
            </section>

            {(s.boss || s.school_count > 0) && (
                <section aria-label="Extras" className="mt-4 rounded-3xl border border-line bg-white p-5">
                    {s.boss && (
                        <p>
                            Boss round: {s.boss.correct} of {s.boss.total} right
                        </p>
                    )}
                    {s.school_count > 0 && <p>School-test questions kept: {s.school_count}</p>}
                </section>
            )}
        </>
    );

    return viewer === 'student' ? (
        <StudentShell>{body}</StudentShell>
    ) : (
        <AdminShell title="Weekly summary">
            <div className="max-w-md">{body}</div>
        </AdminShell>
    );
}
