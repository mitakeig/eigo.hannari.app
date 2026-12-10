import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import AdminShell, { button } from '../../components/AdminShell';

interface Issue {
    question: string | null;
    field: string;
    message: string;
}
interface Warning {
    question: string;
    message: string;
}
interface Change {
    external_id: string;
    status: string;
    changed_fields: string[];
    can_update: boolean;
}
interface Preview {
    batch: string | null;
    total: number;
    new_count: number;
    unchanged_count: number;
    per_topic: { topic: string; count: number }[];
    issues: Issue[];
    warnings: Warning[];
    existing_changes: Change[];
    importable: boolean;
}

export default function ImportPreview({
    preview,
    json,
    errors,
}: {
    preview: Preview;
    json: string;
    errors?: Record<string, string>;
}) {
    const [onExisting, setOnExisting] = useState<'skip' | 'update'>('skip');
    const [busy, setBusy] = useState(false);

    return (
        <AdminShell title="Import preview">
            <Head title="Import preview" />
            <p className="mb-4 rounded-lg border border-[#DDE1EC] bg-white px-4 py-3 text-sm">
                Nothing has been saved yet. Batch: <strong>{preview.batch ?? '(missing)'}</strong> · {preview.total}{' '}
                valid question(s) · {preview.new_count} new · {preview.unchanged_count} already saved and unchanged.
            </p>

            {preview.issues.length > 0 && (
                <section aria-labelledby="issues" className="mb-6 rounded-lg border border-[#B8125F] bg-white p-4">
                    <h2 id="issues" className="mb-2 font-semibold text-[#B8125F]">
                        Errors ({preview.issues.length}) — fix the file; it cannot be imported
                    </h2>
                    <ul className="list-disc pl-5 text-sm">
                        {preview.issues.map((issue, i) => (
                            <li key={i}>
                                <strong>{issue.question ?? 'File'}</strong> · {issue.field}: {issue.message}
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {preview.warnings.length > 0 && (
                <section aria-labelledby="warnings" className="mb-6 rounded-lg border border-[#DDE1EC] bg-white p-4">
                    <h2 id="warnings" className="mb-2 font-semibold">
                        Warnings ({preview.warnings.length}) — check these by eye; they do not block the import
                    </h2>
                    <ul className="list-disc pl-5 text-sm">
                        {preview.warnings.map((w, i) => (
                            <li key={i}>
                                <strong>{w.question}</strong> · {w.message}
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {preview.per_topic.length > 0 && (
                <section aria-labelledby="topics" className="mb-6">
                    <h2 id="topics" className="mb-2 font-semibold">
                        By topic
                    </h2>
                    <ul className="text-sm">
                        {preview.per_topic.map((t) => (
                            <li key={t.topic}>
                                {t.topic}: {t.count}
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            {preview.existing_changes.length > 0 && (
                <section aria-labelledby="existing" className="mb-6 rounded-lg border border-[#DDE1EC] bg-white p-4">
                    <h2 id="existing" className="mb-2 font-semibold">
                        Already saved, but the file differs ({preview.existing_changes.length})
                    </h2>
                    <ul className="mb-3 list-disc pl-5 text-sm">
                        {preview.existing_changes.map((c) => (
                            <li key={c.external_id}>
                                <strong>{c.external_id}</strong> ({c.status}) differs in {c.changed_fields.join(', ')}
                                {!c.can_update && ' — published, so it will not be changed'}
                            </li>
                        ))}
                    </ul>
                    <fieldset>
                        <legend className="mb-1 text-sm font-medium">What to do with them</legend>
                        <label className="mr-5 inline-flex min-h-11 items-center gap-2">
                            <input
                                type="radio"
                                checked={onExisting === 'skip'}
                                onChange={() => setOnExisting('skip')}
                            />
                            Skip (keep what is saved)
                        </label>
                        <label className="inline-flex min-h-11 items-center gap-2">
                            <input
                                type="radio"
                                checked={onExisting === 'update'}
                                onChange={() => setOnExisting('update')}
                            />
                            Update drafts from the file
                        </label>
                    </fieldset>
                </section>
            )}

            {errors?.json && (
                <p role="alert" className="mb-3 text-sm text-[#B8125F]">
                    {errors.json}
                </p>
            )}

            <div className="flex items-center gap-4">
                <button
                    type="button"
                    className={button}
                    disabled={!preview.importable || busy}
                    onClick={() =>
                        router.post(
                            '/admin/import/commit',
                            { json, on_existing: onExisting },
                            { onStart: () => setBusy(true), onFinish: () => setBusy(false) },
                        )
                    }
                >
                    {busy ? 'Saving…' : `Save ${preview.total} as drafts`}
                </button>
                <Link href="/admin/import" className="min-h-11 content-center underline">
                    Back
                </Link>
            </div>
        </AdminShell>
    );
}
