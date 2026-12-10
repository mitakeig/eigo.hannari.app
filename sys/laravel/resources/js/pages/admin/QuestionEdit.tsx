import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

import AdminShell, { button, buttonPlain, field } from '../../components/AdminShell';

interface Question {
    id: number;
    topic_id: number;
    level: string;
    theme: string | null;
    stem: string;
    options: string[];
    answer_index: number;
    explanation: string;
    source_url: string | null;
    status: 'draft' | 'approved' | 'retired';
    batch: string | null;
    external_id: string | null;
}

const STATUS_LABEL = { draft: 'Draft', approved: 'Approved (students get it)', retired: 'Retired' } as const;

export default function QuestionEdit({
    question,
    topics,
    locked,
}: {
    question: Question;
    topics: { id: number; name: string }[];
    locked: boolean;
}) {
    const form = useForm({
        topic_id: question.topic_id,
        level: question.level,
        theme: question.theme ?? '',
        stem: question.stem,
        options: question.options,
        answer_index: question.answer_index,
        explanation: question.explanation,
        source_url: question.source_url ?? '',
    });
    const [oneAnswer, setOneAnswer] = useState(false);
    const [explanationOk, setExplanationOk] = useState(false);
    const errors = form.errors as Record<string, string | undefined>;
    const url = `/admin/questions/${question.id}`;

    function save(event: FormEvent) {
        event.preventDefault();
        form.put(url);
    }
    function setOption(index: number, value: string) {
        form.setData(
            'options',
            form.data.options.map((o, i) => (i === index ? value : o)),
        );
    }
    const error = (name: string) =>
        errors[name] && (
            <p role="alert" className="mt-1 text-sm text-[#B8125F]">
                {errors[name]}
            </p>
        );

    return (
        <AdminShell title="Edit question">
            <Head title="Edit question" />
            <p className="mb-4 text-sm text-[#55607A]">
                Status: <strong>{STATUS_LABEL[question.status]}</strong> · Batch {question.batch} · id{' '}
                {question.external_id}
            </p>

            {locked && (
                <p className="mb-4 rounded-lg border border-[#DDE1EC] bg-white px-4 py-3 text-sm">
                    This question has been published, so its topic, sentence, choices and answer are locked: answers
                    were recorded against them. You can still fix the explanation, source and theme. To change the rest,
                    make a new version (the old one is retired and kept as history).
                </p>
            )}

            <form onSubmit={save} className="flex max-w-2xl flex-col gap-4" noValidate>
                <label className="text-sm font-medium">
                    Topic
                    <select
                        className={field}
                        value={form.data.topic_id}
                        disabled={locked}
                        onChange={(e) => form.setData('topic_id', Number(e.target.value))}
                    >
                        {topics.map((t) => (
                            <option key={t.id} value={t.id}>
                                {t.name}
                            </option>
                        ))}
                    </select>
                    {error('topic_id')}
                </label>

                <label className="text-sm font-medium">
                    Sentence (one blank written as ____)
                    <textarea
                        className="w-full rounded-lg border border-[#DDE1EC] bg-white p-3 text-base"
                        rows={3}
                        value={form.data.stem}
                        disabled={locked}
                        onChange={(e) => form.setData('stem', e.target.value)}
                    />
                    {error('stem')}
                </label>

                <fieldset>
                    <legend className="mb-1 text-sm font-medium">Choices (select the correct one)</legend>
                    {form.data.options.map((option, i) => (
                        <div key={i} className="mb-2 flex items-center gap-3">
                            <input
                                type="radio"
                                name="answer"
                                aria-label={`Choice ${i + 1} is correct`}
                                checked={form.data.answer_index === i}
                                disabled={locked}
                                onChange={() => form.setData('answer_index', i)}
                            />
                            <input
                                className={field}
                                aria-label={`Choice ${i + 1}`}
                                value={option}
                                disabled={locked}
                                onChange={(e) => setOption(i, e.target.value)}
                            />
                        </div>
                    ))}
                    {error('options')}
                    {error('answer_index')}
                </fieldset>

                <label className="text-sm font-medium">
                    Explanation
                    <textarea
                        className="w-full rounded-lg border border-[#DDE1EC] bg-white p-3 text-base"
                        rows={3}
                        value={form.data.explanation}
                        onChange={(e) => form.setData('explanation', e.target.value)}
                    />
                    {error('explanation')}
                </label>

                <label className="text-sm font-medium">
                    Source URL (optional)
                    <input
                        className={field}
                        value={form.data.source_url}
                        onChange={(e) => form.setData('source_url', e.target.value)}
                    />
                    {error('source_url')}
                </label>

                <div className="grid grid-cols-2 gap-3">
                    <label className="text-sm font-medium">
                        Level
                        <input
                            className={field}
                            value={form.data.level}
                            onChange={(e) => form.setData('level', e.target.value)}
                        />
                        {error('level')}
                    </label>
                    <label className="text-sm font-medium">
                        Theme (optional)
                        <input
                            className={field}
                            value={form.data.theme}
                            onChange={(e) => form.setData('theme', e.target.value)}
                        />
                    </label>
                </div>

                <div className="flex flex-wrap items-center gap-3">
                    <button type="submit" className={button} disabled={form.processing}>
                        Save
                    </button>
                    <Link href="/admin" className="min-h-11 content-center underline">
                        Back to the list
                    </Link>
                </div>
            </form>

            <section className="mt-8 max-w-2xl rounded-lg border border-[#DDE1EC] bg-white p-4" aria-label="Publish">
                {question.status === 'draft' && (
                    <>
                        <h2 className="mb-2 font-semibold">Approve</h2>
                        <label className="flex min-h-11 items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                checked={oneAnswer}
                                onChange={(e) => setOneAnswer(e.target.checked)}
                            />
                            Exactly one choice is correct
                        </label>
                        <label className="flex min-h-11 items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                checked={explanationOk}
                                onChange={(e) => setExplanationOk(e.target.checked)}
                            />
                            The explanation is correct
                        </label>
                        <div className="mt-2 flex flex-wrap gap-3">
                            <button
                                type="button"
                                className={button}
                                disabled={!oneAnswer || !explanationOk}
                                onClick={() =>
                                    router.post(`${url}/approve`, {
                                        confirm_one_answer: oneAnswer,
                                        confirm_explanation: explanationOk,
                                    })
                                }
                            >
                                Approve
                            </button>
                            <button type="button" className={buttonPlain} onClick={() => router.post(`${url}/retire`)}>
                                Reject (retire)
                            </button>
                        </div>
                    </>
                )}
                {question.status === 'approved' && (
                    <>
                        <h2 className="mb-2 font-semibold">Published</h2>
                        <div className="flex flex-wrap gap-3">
                            <button type="button" className={buttonPlain} onClick={() => router.post(`${url}/replace`)}>
                                Replace with a new version
                            </button>
                            <button type="button" className={buttonPlain} onClick={() => router.post(`${url}/retire`)}>
                                Withdraw (retire)
                            </button>
                        </div>
                    </>
                )}
                {question.status === 'retired' && (
                    <p className="text-sm">This question is retired and is not shown to students.</p>
                )}
            </section>
        </AdminShell>
    );
}
