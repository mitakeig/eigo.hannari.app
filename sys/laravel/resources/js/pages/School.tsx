import { Head, Link } from '@inertiajs/react';
import { useRef, useState } from 'react';
import type { FormEvent } from 'react';

import StudentShell, { Stem } from '../components/StudentShell';
import { ApiError, api } from '../lib/api';

interface Item {
    id: number;
    topic_id: number;
    topic: string;
    stem: string;
    options: string[];
    answer_index: number;
    note: string | null;
}

interface Props {
    items: Item[];
    topics: { id: number; name: string }[];
    limits: { items: number; stem: number; option: number; note: number };
}

const EMPTY = { topic_id: 0, stem: '', options: ['', '', '', ''], answer_index: 0, note: '' };

export default function School({ items: initial, topics, limits }: Props) {
    const [items, setItems] = useState(initial);
    const [form, setForm] = useState({ ...EMPTY, topic_id: topics[0]?.id ?? 0 });
    const [editing, setEditing] = useState<number | null>(null);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [status, setStatus] = useState<string | null>(null);
    const [sending, setSending] = useState(false);
    const stemInput = useRef<HTMLTextAreaElement>(null);

    function fail(error: unknown) {
        if (error instanceof ApiError && error.status === 422) {
            const next: Record<string, string> = {};
            for (const [field, messages] of Object.entries(error.errors)) next[field] = messages[0];
            setErrors(next);
        } else {
            setErrors({ form: 'Could not save. Check your connection and try again.' });
        }
    }

    async function save(event: FormEvent) {
        event.preventDefault();
        setSending(true);
        setErrors({});
        setStatus(null);
        try {
            const body = { ...form, note: form.note.trim() || null };
            const path = editing === null ? '/api/school-mistakes' : `/api/school-mistakes/${editing}`;
            const { item } = await api<{ item: Item }>(path, body, editing === null ? undefined : 'PUT');
            setItems((list) => (editing === null ? [item, ...list] : list.map((i) => (i.id === item.id ? item : i))));
            setStatus(editing === null ? 'Added. It will come back in your review tomorrow.' : 'Saved.');
            setEditing(null);
            setForm({ ...EMPTY, topic_id: form.topic_id });
            stemInput.current?.focus();
        } catch (error) {
            fail(error);
        } finally {
            setSending(false);
        }
    }

    function edit(item: Item) {
        setEditing(item.id);
        setErrors({});
        setStatus(null);
        setForm({
            topic_id: item.topic_id,
            stem: item.stem,
            options: item.options,
            answer_index: item.answer_index,
            note: item.note ?? '',
        });
        stemInput.current?.focus();
    }

    async function remove(item: Item) {
        setErrors({});
        try {
            await api(`/api/school-mistakes/${item.id}`, undefined, 'DELETE');
            setItems((list) => list.filter((i) => i.id !== item.id));
            setStatus('Deleted.');
        } catch (error) {
            fail(error);
        }
    }

    const field = 'mt-1 w-full rounded-xl border-2 border-muted bg-white px-3 py-2 text-lg';

    return (
        <StudentShell active="review">
            <Head title="School mistakes" />
            <Link href="/review" className="flex min-h-11 items-center underline">
                ← Review
            </Link>
            <h1 className="text-3xl font-bold">Add a mistake from a school test</h1>
            <p className="mt-1 text-muted">
                Type the sentence with <b>____</b> for the blank and four choices. It is only yours, and it comes back
                in your review.
            </p>
            <p className="mt-1 text-sm text-muted">
                Write the sentence in your own words. Please do not copy the test word for word.
            </p>

            <form onSubmit={(e) => void save(e)} className="mt-5 flex flex-col gap-4" noValidate>
                <label className="block font-semibold">
                    Topic
                    <select
                        className={field}
                        value={form.topic_id}
                        onChange={(e) => setForm({ ...form, topic_id: Number(e.target.value) })}
                    >
                        {topics.map((t) => (
                            <option key={t.id} value={t.id}>
                                {t.name}
                            </option>
                        ))}
                    </select>
                    {errors.topic_id && <Error text={errors.topic_id} />}
                </label>

                <label className="block font-semibold">
                    Sentence (use ____ for the blank)
                    <textarea
                        ref={stemInput}
                        rows={3}
                        maxLength={limits.stem}
                        className={field}
                        value={form.stem}
                        onChange={(e) => setForm({ ...form, stem: e.target.value })}
                    />
                    {errors.stem && <Error text={errors.stem} />}
                </label>

                <fieldset>
                    <legend className="font-semibold">Four choices (mark the right one)</legend>
                    {form.options.map((option, i) => (
                        <div key={i} className="mt-2 flex items-center gap-3">
                            <input
                                type="radio"
                                name="answer"
                                aria-label={`Choice ${i + 1} is the right answer`}
                                className="h-6 w-6"
                                checked={form.answer_index === i}
                                onChange={() => setForm({ ...form, answer_index: i })}
                            />
                            <input
                                aria-label={`Choice ${i + 1}`}
                                maxLength={limits.option}
                                className={`${field} mt-0`}
                                value={option}
                                onChange={(e) =>
                                    setForm({
                                        ...form,
                                        options: form.options.map((o, n) => (n === i ? e.target.value : o)),
                                    })
                                }
                            />
                        </div>
                    ))}
                    {errors.options && <Error text={errors.options} />}
                    {errors.answer_index && <Error text={errors.answer_index} />}
                </fieldset>

                <label className="block font-semibold">
                    Note (optional: why it is right)
                    <input
                        maxLength={limits.note}
                        className={field}
                        value={form.note}
                        onChange={(e) => setForm({ ...form, note: e.target.value })}
                    />
                    {errors.note && <Error text={errors.note} />}
                </label>

                {errors.form && <Error text={errors.form} />}
                <button
                    type="submit"
                    disabled={sending}
                    className="min-h-14 rounded-2xl bg-brand text-lg font-semibold text-white"
                >
                    {editing === null ? 'Add to my review' : 'Save changes'}
                </button>
                {editing !== null && (
                    <button
                        type="button"
                        className="min-h-11 underline"
                        onClick={() => {
                            setEditing(null);
                            setForm({ ...EMPTY, topic_id: form.topic_id });
                        }}
                    >
                        Cancel editing
                    </button>
                )}
                <p role="status" className="text-muted">
                    {status}
                </p>
            </form>

            <h2 className="mt-6 text-xl font-bold">
                My school questions ({items.length}/{limits.items})
            </h2>
            <ul className="mt-3 flex flex-col gap-3">
                {items.map((item) => (
                    <li key={item.id} className="rounded-3xl border border-line bg-white p-5">
                        <p className="text-lg">
                            <Stem text={item.stem} />
                        </p>
                        <p className="mt-1 text-sm text-muted">
                            {item.topic} · answer: {item.options[item.answer_index]}
                        </p>
                        <div className="mt-2 flex gap-4">
                            <button
                                type="button"
                                className="min-h-11 font-semibold underline"
                                onClick={() => edit(item)}
                            >
                                Edit
                            </button>
                            <button type="button" className="min-h-11 underline" onClick={() => void remove(item)}>
                                Delete
                            </button>
                        </div>
                    </li>
                ))}
            </ul>
            {items.length === 0 && <p className="mt-3 text-muted">Nothing here yet.</p>}
        </StudentShell>
    );
}

function Error({ text }: { text: string }) {
    return (
        <p role="alert" className="mt-1 text-sm font-normal text-pink-ink">
            {text}
        </p>
    );
}
