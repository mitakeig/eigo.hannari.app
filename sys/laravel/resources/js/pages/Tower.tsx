import { Head, Link } from '@inertiajs/react';
import { useEffect } from 'react';

import StudentShell from '../components/StudentShell';
import { LOCK_PERCENT } from '../lib/api';
import type { Tower as TowerData, TowerTopic } from '../lib/api';
import { recordProgress } from '../lib/cards';

/** Top to bottom: not measured yet, then the lowest mastery down to the highest. */
function floors(topics: TowerTopic[]): TowerTopic[] {
    const measured = topics
        .filter((t) => t.status !== 'not_measured')
        .sort((a, b) => (a.percent ?? 0) - (b.percent ?? 0));
    return [...topics.filter((t) => t.status === 'not_measured'), ...measured];
}

function Chart({ weeks }: { weeks: TowerData['weeks'] }) {
    const xs = [30, 110, 190, 270];
    const y = (p: number) => 70 - p * 0.6;
    const points = weeks.map((w, i) => (w.percent === null ? null : { x: xs[i], y: y(w.percent), p: w.percent }));
    const segments: string[] = [];
    let run: string[] = [];
    points.forEach((pt) => {
        if (pt) run.push(`${pt.x},${pt.y}`);
        else if (run.length) {
            segments.push(run.join(' '));
            run = [];
        }
    });
    if (run.length) segments.push(run.join(' '));
    const known = points.filter((p) => p !== null);
    const description = weeks
        .map((w, i) => `week ${i + 1}: ${w.percent === null ? 'no answers' : `${w.percent}%`}`)
        .join(', ');

    return (
        <svg viewBox="0 0 300 100" className="mt-2 w-full" role="img" aria-label={`Accuracy by week. ${description}`}>
            {segments.map((pts) => (
                <polyline key={pts} points={pts} fill="none" stroke="#2B4EFF" strokeWidth="3" strokeLinecap="round" />
            ))}
            {known.map((pt) => (
                <circle key={pt.x} cx={pt.x} cy={pt.y} r="5" fill="#F5538A" stroke="#12182B" strokeWidth="1.5" />
            ))}
            {weeks.map((_, i) => (
                <text key={i} x={xs[i]} y="94" textAnchor="middle" fontSize="11" fill="#55607A">
                    {i === 3 ? 'This week' : `Week ${i + 1}`}
                </text>
            ))}
        </svg>
    );
}

export default function Tower({ tower }: { tower: TowerData }) {
    const list = floors(tower.topics);
    const building = tower.topics.find((t) => t.topic_id === tower.building_now);
    const known = tower.weeks.filter((w) => w.percent !== null);
    const nothingYet = tower.topics.every((t) => t.status === 'not_measured');

    // Reward cards open on this device only (Step 15).
    useEffect(() => {
        recordProgress({ lockedIn: tower.locked_in, topicCount: tower.topics.length });
    }, [tower.locked_in, tower.topics.length]);

    return (
        <StudentShell active="tower">
            <Head title="Tower" />
            <h1 className="text-3xl font-bold">Your tower</h1>
            <p className="mt-1 text-muted">
                Each floor is a grammar topic. Reach {LOCK_PERCENT}% to lock it in. Locked in: {tower.locked_in} of{' '}
                {tower.topics.length}.
            </p>

            <div className="mt-4 flex justify-center" aria-hidden>
                <svg width="20" height="44" viewBox="0 0 20 44">
                    <line x1="10" y1="0" x2="10" y2="14" stroke="#12182B" strokeWidth="2" />
                    <polygon points="10,12 19,40 1,40" fill="#2B4EFF" />
                </svg>
            </div>
            <ol className="flex flex-col gap-2" aria-label="Topics, lowest floor last">
                {list.map((t, i) => {
                    const fromBottom = list.length - 1 - i;
                    const inset = (list.length - 1 - fromBottom) * 1.2;
                    const isBuilding = t.topic_id === tower.building_now;
                    const style =
                        t.status === 'not_measured'
                            ? 'border-2 border-dashed border-muted text-muted'
                            : isBuilding
                              ? 'border-2 border-pink-ink bg-[#FFD3E3]'
                              : t.status === 'locked_in'
                                ? 'bg-brand text-white'
                                : 'border-2 border-brand bg-brand-soft';
                    return (
                        <li
                            key={t.topic_id}
                            style={{ marginInline: `${inset}%` }}
                            className={`flex min-h-14 items-center justify-between gap-2 rounded-xl px-4 py-2 font-semibold ${style}`}
                        >
                            <span>{t.name}</span>
                            <span className="shrink-0 text-right">
                                {t.status === 'not_measured'
                                    ? 'Not measured yet'
                                    : `${t.percent}%${isBuilding ? ' · building' : ''}${t.status === 'locked_in' ? ' · locked in' : ''}`}
                            </span>
                        </li>
                    );
                })}
            </ol>

            <section className="mt-5 rounded-3xl border border-line bg-white p-5" aria-label="Next floor">
                {building ? (
                    <div className="flex items-center justify-between gap-3">
                        <div>
                            <p className="text-sm font-semibold tracking-wide text-muted uppercase">Next floor</p>
                            <p className="text-lg font-semibold">
                                {building.name}: {building.percent}% to {LOCK_PERCENT}%
                            </p>
                        </div>
                        <Link
                            href={`/round?kind=drill&topic=${building.topic_id}`}
                            className="flex min-h-11 shrink-0 items-center font-semibold text-brand"
                        >
                            Drill →
                        </Link>
                    </div>
                ) : (
                    <p className="text-muted">
                        {nothingYet
                            ? 'Answer at least 5 questions in a topic and its floor appears.'
                            : 'Every measured floor is locked in. Great work!'}
                    </p>
                )}
            </section>

            <section className="mt-4 rounded-3xl border border-line bg-white p-5" aria-label="Accuracy, last 4 weeks">
                <div className="flex items-baseline justify-between gap-3">
                    <h2 className="font-semibold">Accuracy, last 4 weeks</h2>
                    {known.length > 0 && (
                        <span className="text-xl font-bold">
                            {known.length > 1 ? `${known[0].percent}% → ` : ''}
                            {known[known.length - 1].percent}%
                        </span>
                    )}
                </div>
                {known.length > 0 ? (
                    <Chart weeks={tower.weeks} />
                ) : (
                    <p className="mt-2 text-muted">Your first answers will start this line.</p>
                )}
            </section>
        </StudentShell>
    );
}
