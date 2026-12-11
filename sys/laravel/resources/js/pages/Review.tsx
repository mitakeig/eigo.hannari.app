import { Head, Link } from '@inertiajs/react';

import StudentShell, { Stem } from '../components/StudentShell';
import type { ReviewOverview } from '../lib/api';

const STEPS = [1, 3, 7, 14];

function Dots({ step }: { step: number }) {
    return (
        <span role="img" aria-label={`Step ${step} of 4`} className="flex gap-1.5">
            {[1, 2, 3, 4].map((n) => (
                <span
                    key={n}
                    className={`h-3.5 w-3.5 rounded-full border-2 border-brand ${n <= step ? 'bg-brand' : 'bg-white'}`}
                />
            ))}
        </span>
    );
}

export default function Review({ review }: { review: ReviewOverview }) {
    return (
        <StudentShell active="review">
            <Head title="Review" />
            <h1 className="text-3xl font-bold">Review queue</h1>
            <p className="mt-1 text-muted">
                {review.due_count > 0
                    ? `${review.due_count} ${review.due_count === 1 ? 'mistake is' : 'mistakes are'} due today`
                    : 'Nothing is due today'}
            </p>

            <section className="mt-5 rounded-3xl border border-line bg-white p-5" aria-label="How review works">
                <p className="font-semibold">A missed question returns in 1, 3, 7, then 14 days</p>
                <ol className="mt-3 flex items-center justify-between" aria-label="Review gaps in days">
                    {STEPS.map((days, i) => (
                        <li key={days} className="flex items-center gap-2">
                            <span
                                className={`flex h-12 w-12 items-center justify-center rounded-full text-lg font-bold text-white ${
                                    i === STEPS.length - 1 ? 'bg-ink' : 'bg-brand'
                                }`}
                            >
                                {days}
                            </span>
                            {i < STEPS.length - 1 && (
                                <span aria-hidden className="text-muted">
                                    →
                                </span>
                            )}
                        </li>
                    ))}
                </ol>
            </section>

            <ul className="mt-4 flex flex-col gap-3">
                {review.items.map((item) => (
                    <li key={item.question_id} className="rounded-3xl border border-line bg-white p-5">
                        <p className="text-lg">
                            <Stem text={item.stem} />
                        </p>
                        <div className="mt-3 flex flex-wrap items-center gap-x-3 gap-y-2">
                            <span className="rounded-full bg-brand-soft px-3 py-1 text-sm font-semibold text-[#1F3FD1]">
                                {item.topic}
                            </span>
                            <span className="text-sm text-muted">Step {item.step} of 4</span>
                            <span className="text-sm text-muted">
                                · {item.is_due ? 'Due today' : `Due ${item.due_date}`}
                            </span>
                            <span className="ml-auto">
                                <Dots step={item.step} />
                            </span>
                        </div>
                    </li>
                ))}
            </ul>

            {review.items.length === 0 && (
                <p className="mt-6 text-center text-muted">No mistakes are waiting. Keep going!</p>
            )}

            <Link
                href="/school"
                className="mt-4 flex min-h-12 items-center justify-center rounded-2xl border-2 border-brand font-semibold text-brand"
            >
                Add a mistake from a school test
            </Link>

            {review.due_count > 0 ? (
                <Link
                    href="/round?kind=review"
                    className="mt-4 flex min-h-14 items-center justify-center rounded-2xl bg-brand text-lg font-semibold text-white"
                >
                    Review {review.round_size} now
                </Link>
            ) : (
                review.items.length > 0 && (
                    <p className="mt-4 rounded-2xl bg-white p-4 text-center text-muted">Nothing to review right now.</p>
                )
            )}
        </StudentShell>
    );
}
