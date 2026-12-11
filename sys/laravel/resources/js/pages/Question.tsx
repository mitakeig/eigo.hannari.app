import { Head, Link } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import { Stem } from '../components/StudentShell';
import { ApiError, api, sendAnswer, startRound } from '../lib/api';
import type { AnswerResult, Round, RoundKind, Today } from '../lib/api';

type Phase = 'loading' | 'asking' | 'feedback' | 'done' | 'unavailable';

/** `/round`, `/round?kind=drill&topic=3`, `/round?kind=review` */
function kindFromUrl(): RoundKind {
    const params = new URLSearchParams(window.location.search);
    const topic = Number(params.get('topic'));
    if (params.get('kind') === 'drill' && topic > 0) return { kind: 'drill', topic_id: topic };
    if (params.get('kind') === 'review') return { kind: 'review' };
    if (params.get('kind') === 'boss') return { kind: 'boss' };
    return {};
}

export default function Question() {
    const [round, setRound] = useState<Round | null>(null);
    const [phase, setPhase] = useState<Phase>('loading');
    const [index, setIndex] = useState(0);
    const [chosen, setChosen] = useState<number | null>(null);
    const [result, setResult] = useState<AnswerResult | null>(null);
    const [correct, setCorrect] = useState(0);
    const [answered, setAnswered] = useState(0);
    const [sending, setSending] = useState(false);
    const [problem, setProblem] = useState<string | null>(null);
    const [today, setToday] = useState<Today | null>(null);
    const [cleared, setCleared] = useState<boolean | null>(null);
    const shownAt = useRef(Date.now());
    const loaded = useRef(false);
    const nextButton = useRef<HTMLButtonElement>(null);

    const finish = useCallback(async () => {
        setPhase('done');
        try {
            setToday(await api<Today>('/api/today'));
        } catch {
            /* the result still shows without the goal line */
        }
    }, []);

    useEffect(() => {
        if (loaded.current) return;
        loaded.current = true;
        startRound(kindFromUrl())
            .then((r) => {
                setRound(r);
                setCorrect(r.correct);
                setAnswered(r.answered);
                const next = r.questions.findIndex((q) => !q.answered);
                if (next === -1) void finish();
                else {
                    setIndex(next);
                    setPhase('asking');
                    shownAt.current = Date.now();
                }
            })
            .catch((error: unknown) => {
                setProblem(
                    error instanceof ApiError && error.status === 409
                        ? error.message
                        : 'Could not start the round. Check your connection and try again.',
                );
                setPhase('unavailable');
            });
    }, [finish]);

    useEffect(() => {
        if (phase === 'feedback') nextButton.current?.focus();
    }, [phase]);

    async function choose(option: number) {
        if (!round || sending) return;
        setChosen(option);
        setSending(true);
        setProblem(null);
        try {
            const r = await sendAnswer(round.round_id, round.questions[index].id, option, Date.now() - shownAt.current);
            setResult(r);
            setAnswered(r.answered);
            if (r.cleared !== null) setCleared(r.cleared);
            if (!r.repeated && r.is_correct) setCorrect((n) => n + 1);
            setPhase('feedback');
        } catch {
            // The same answer can be sent again safely: a resend is recorded once.
            setProblem('Your answer was not sent. Check your connection, then try again.');
        } finally {
            setSending(false);
        }
    }

    function next() {
        if (!round || !result) return;
        if (result.round_complete || index + 1 >= round.total) {
            void finish();
            return;
        }
        setIndex(index + 1);
        setChosen(null);
        setResult(null);
        setPhase('asking');
        shownAt.current = Date.now();
    }

    if (phase === 'loading') {
        return (
            <Page>
                <p role="status" className="mt-24 text-center text-muted">
                    Getting your round ready…
                </p>
            </Page>
        );
    }
    if (phase === 'unavailable' || !round) {
        return (
            <Page>
                <div className="mt-24 text-center">
                    <p role="alert" className="text-lg">
                        {problem}
                    </p>
                    <Link
                        href="/"
                        className="mt-6 inline-flex min-h-12 items-center rounded-2xl bg-brand px-6 font-semibold text-white"
                    >
                        Back to Home
                    </Link>
                </div>
            </Page>
        );
    }

    if (phase === 'done') {
        const left = today ? today.goal - today.rounds_done : null;
        return (
            <Page>
                <h1 className="mt-16 text-3xl font-bold">
                    {round.mode === 'boss' ? (cleared ? 'Boss cleared!' : 'Good try!') : 'Round complete'}
                </h1>
                {round.mode === 'boss' && (
                    <p className="mt-2 text-muted">
                        {cleared
                            ? 'You turned this week’s mistakes into wins.'
                            : 'These questions will keep coming back until they stick.'}
                    </p>
                )}
                <p className="mt-3 text-2xl">
                    {correct} of {round.total} correct
                </p>
                {today && (
                    <p className="mt-3 text-muted">
                        Today: {today.rounds_done}/{today.goal} rounds
                        {left !== null && left > 0 ? ` · ${left} to go` : ' · goal reached'}
                        {today.streak_days > 0 ? ` · ${today.streak_days}-day streak` : ''}
                    </p>
                )}
                <div className="mt-8 flex flex-col gap-3">
                    <Link
                        href="/"
                        className="flex min-h-14 items-center justify-center rounded-2xl bg-brand text-lg font-semibold text-white"
                    >
                        Back to Home
                    </Link>
                    <Link
                        href="/tower"
                        className="flex min-h-14 items-center justify-center rounded-2xl border border-line bg-white text-lg font-semibold"
                    >
                        See your tower
                    </Link>
                    <a href="/round" className="flex min-h-12 items-center justify-center underline">
                        One more round
                    </a>
                </div>
            </Page>
        );
    }

    const question = round.questions[index];
    const filled = answered;
    const last = result?.round_complete || index + 1 >= round.total;

    return (
        <Page>
            <div className="flex items-center gap-3">
                <Link
                    href="/"
                    aria-label="Leave the round (your progress is kept)"
                    className="flex h-11 w-11 items-center justify-center text-3xl"
                >
                    ✕
                </Link>
                <div
                    className="flex flex-1 gap-2"
                    role="progressbar"
                    aria-label="Round progress"
                    aria-valuemin={0}
                    aria-valuemax={round.total}
                    aria-valuenow={filled}
                >
                    {round.questions.map((q, i) => (
                        <span
                            key={q.id}
                            className={`h-2.5 flex-1 rounded-full ${i < filled ? 'bg-brand' : 'bg-[#C9CDDD]'}`}
                        />
                    ))}
                </div>
                <span className="text-muted">
                    {Math.min(index + 1, round.total)}/{round.total}
                </span>
            </div>

            <p className="mt-5">
                <span className="rounded-full bg-brand-soft px-4 py-2 font-semibold text-[#1F3FD1]">
                    {question.topic}
                </span>
            </p>

            <h1 className="mt-4 rounded-3xl border border-line bg-white p-5 text-2xl leading-relaxed font-semibold">
                <span className="sr-only">Question {index + 1}. </span>
                <Stem text={question.stem} />
            </h1>

            <ul className="mt-4 flex flex-col gap-3" aria-label="Choices">
                {question.options.map((option, i) => {
                    const isRight = result && i === result.correct_index;
                    const isMine = chosen === i;
                    let style = 'border-[#C9CDDD] bg-white';
                    if (phase === 'feedback' && isRight) style = 'border-[#1F3FD1] bg-brand-soft';
                    else if (phase === 'feedback' && isMine) style = 'border-[#8A6A00] bg-[#FFF6D6]';
                    else if (sending && isMine) style = 'border-brand bg-white';
                    return (
                        <li key={option}>
                            <button
                                type="button"
                                disabled={phase === 'feedback' || sending}
                                onClick={() => void choose(i)}
                                className={`flex min-h-16 w-full items-center gap-4 rounded-2xl border-[3px] px-4 text-left text-xl ${style}`}
                            >
                                <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full border-2 border-muted text-base text-muted">
                                    {i + 1}
                                </span>
                                <span className="flex-1">{option}</span>
                                {phase === 'feedback' && isRight && (
                                    <span className="text-base font-semibold">✓ Correct answer</span>
                                )}
                                {phase === 'feedback' && !isRight && isMine && (
                                    <span className="text-base font-semibold">Your answer</span>
                                )}
                            </button>
                        </li>
                    );
                })}
            </ul>

            {problem && (
                <div role="alert" className="mt-4 rounded-2xl border border-[#8A6A00] bg-[#FFF6D6] p-4">
                    <p>{problem}</p>
                    {chosen !== null && (
                        <button
                            type="button"
                            onClick={() => void choose(chosen)}
                            className="mt-2 min-h-11 font-semibold underline"
                        >
                            Send again
                        </button>
                    )}
                </div>
            )}

            {/* Always mounted so screen readers announce the result when its text changes. */}
            <p aria-live="polite" className="sr-only">
                {phase === 'feedback' && result
                    ? `${result.is_correct ? 'Correct.' : 'Incorrect.'} ${result.explanation}`
                    : ''}
            </p>

            {phase === 'feedback' && result && (
                <section className="mt-4 rounded-3xl border border-line bg-white p-5">
                    <h2 className="text-xl font-bold">
                        {result.is_correct ? '✓ Correct' : 'Incorrect — this one will come back soon'}
                    </h2>
                    <p className="mt-2 text-lg">{result.explanation}</p>
                    {result.source_url && (
                        <a
                            href={result.source_url}
                            target="_blank"
                            rel="noreferrer noopener"
                            className="mt-2 inline-flex min-h-11 items-center underline"
                        >
                            Source
                        </a>
                    )}
                    <button
                        ref={nextButton}
                        type="button"
                        onClick={next}
                        className="mt-4 min-h-14 w-full rounded-2xl bg-brand text-lg font-semibold text-white"
                    >
                        {last ? 'Finish round' : 'Next'}
                    </button>
                </section>
            )}
        </Page>
    );
}

function Page({ children }: { children: React.ReactNode }) {
    return (
        <div className="min-h-screen bg-canvas text-ink">
            <Head title="Round" />
            <main className="mx-auto w-full max-w-[430px] px-5 py-5">{children}</main>
        </div>
    );
}
