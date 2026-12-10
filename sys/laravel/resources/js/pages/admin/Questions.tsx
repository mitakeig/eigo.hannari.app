import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import AdminShell, { buttonPlain, field } from '../../components/AdminShell';

interface Row {
    id: number;
    topic: string;
    status: 'draft' | 'approved' | 'retired';
    stem: string;
    batch: string | null;
    external_id: string | null;
}
interface Props {
    questions: Row[];
    topics: { id: number; name: string }[];
    batches: string[];
    filters: { topic: number | null; status: string | null; batch: string | null };
    counts: { draft: number; approved: number; retired: number };
    errors?: Record<string, string>;
}

const STATUS_LABEL = { draft: 'Draft', approved: 'Approved', retired: 'Retired' } as const;

export default function Questions({ questions, topics, batches, filters, counts, errors }: Props) {
    const [selected, setSelected] = useState<number[]>([]);
    const [oneAnswer, setOneAnswer] = useState(false);
    const [explanationOk, setExplanationOk] = useState(false);

    function filter(name: string, value: string) {
        router.get('/admin', { ...filters, [name]: value || undefined }, { preserveState: true });
    }
    const confirm = { confirm_one_answer: oneAnswer, confirm_explanation: explanationOk };
    const drafts = questions.filter((q) => q.status === 'draft');

    return (
        <AdminShell title="Questions">
            <Head title="Questions" />
            <p className="mb-4 text-sm text-[#55607A]">
                {counts.draft} draft · {counts.approved} approved · {counts.retired} retired
            </p>

            <div className="mb-4 flex flex-wrap gap-3">
                <label className="text-sm">
                    Topic
                    <select
                        className={field}
                        value={filters.topic ?? ''}
                        onChange={(e) => filter('topic', e.target.value)}
                    >
                        <option value="">All</option>
                        {topics.map((t) => (
                            <option key={t.id} value={t.id}>
                                {t.name}
                            </option>
                        ))}
                    </select>
                </label>
                <label className="text-sm">
                    Status
                    <select
                        className={field}
                        value={filters.status ?? ''}
                        onChange={(e) => filter('status', e.target.value)}
                    >
                        <option value="">All</option>
                        <option value="draft">Draft</option>
                        <option value="approved">Approved</option>
                        <option value="retired">Retired</option>
                    </select>
                </label>
                <label className="text-sm">
                    Batch
                    <select
                        className={field}
                        value={filters.batch ?? ''}
                        onChange={(e) => filter('batch', e.target.value)}
                    >
                        <option value="">All</option>
                        {batches.map((b) => (
                            <option key={b} value={b}>
                                {b}
                            </option>
                        ))}
                    </select>
                </label>
            </div>

            {drafts.length > 0 && (
                <fieldset className="mb-4 rounded-lg border border-[#DDE1EC] bg-white p-4">
                    <legend className="px-1 text-sm font-medium">Approve drafts</legend>
                    <p className="mb-2 text-sm text-[#55607A]">
                        Students only get approved questions. Tick both checks (a person must confirm them), then
                        approve the selected drafts{filters.batch ? ' or publish the whole batch' : ''}.
                    </p>
                    <label className="flex min-h-11 items-center gap-2 text-sm">
                        <input type="checkbox" checked={oneAnswer} onChange={(e) => setOneAnswer(e.target.checked)} />
                        Exactly one choice is correct in each question I approve
                    </label>
                    <label className="flex min-h-11 items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={explanationOk}
                            onChange={(e) => setExplanationOk(e.target.checked)}
                        />
                        The explanations are correct
                    </label>
                    {(errors?.confirm_one_answer || errors?.confirm_explanation || errors?.ids) && (
                        <p role="alert" className="text-sm text-[#B8125F]">
                            {errors.confirm_one_answer ?? errors.confirm_explanation ?? errors.ids}
                        </p>
                    )}
                    <div className="mt-2 flex flex-wrap gap-3">
                        <button
                            type="button"
                            className={buttonPlain}
                            disabled={selected.length === 0}
                            onClick={() =>
                                router.post(
                                    '/admin/questions/approve',
                                    { ids: selected, ...confirm },
                                    { onSuccess: () => setSelected([]) },
                                )
                            }
                        >
                            Approve selected ({selected.length})
                        </button>
                        {filters.batch && (
                            <button
                                type="button"
                                className={buttonPlain}
                                onClick={() =>
                                    router.post('/admin/batches/approve', { batch: filters.batch, ...confirm })
                                }
                            >
                                Publish batch “{filters.batch}”
                            </button>
                        )}
                    </div>
                </fieldset>
            )}

            <div className="overflow-x-auto rounded-lg border border-[#DDE1EC] bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-[#DDE1EC] bg-[#F5F6FA]">
                        <tr>
                            <th className="px-3 py-2">
                                <span className="sr-only">Select</span>
                            </th>
                            <th className="px-3 py-2">Status</th>
                            <th className="px-3 py-2">Topic</th>
                            <th className="px-3 py-2">Sentence</th>
                            <th className="px-3 py-2">Batch · id</th>
                        </tr>
                    </thead>
                    <tbody>
                        {questions.map((q) => (
                            <tr key={q.id} className="border-b border-[#DDE1EC] last:border-0">
                                <td className="px-3 py-2">
                                    {q.status === 'draft' && (
                                        <input
                                            type="checkbox"
                                            aria-label={`Select question ${q.external_id ?? q.id}`}
                                            checked={selected.includes(q.id)}
                                            onChange={(e) =>
                                                setSelected(
                                                    e.target.checked
                                                        ? [...selected, q.id]
                                                        : selected.filter((id) => id !== q.id),
                                                )
                                            }
                                        />
                                    )}
                                </td>
                                <td className="px-3 py-2 font-medium">{STATUS_LABEL[q.status]}</td>
                                <td className="px-3 py-2">{q.topic}</td>
                                <td className="px-3 py-2">
                                    <Link href={`/admin/questions/${q.id}`} className="underline">
                                        {q.stem}
                                    </Link>
                                </td>
                                <td className="px-3 py-2 text-[#55607A]">
                                    {q.batch} · {q.external_id}
                                </td>
                            </tr>
                        ))}
                        {questions.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-3 py-6 text-center text-[#55607A]">
                                    No questions match. Import a file to add some.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
        </AdminShell>
    );
}
