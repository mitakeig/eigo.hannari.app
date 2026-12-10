import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import type { ChangeEvent } from 'react';

import AdminShell, { button } from '../../components/AdminShell';

export default function Import({ errors }: { errors?: Record<string, string> }) {
    const [json, setJson] = useState('');
    const [busy, setBusy] = useState(false);

    function readFile(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        if (file) void file.text().then(setJson);
    }

    return (
        <AdminShell title="Import questions">
            <Head title="Import questions" />
            <p className="mb-4 text-sm text-[#55607A]">
                Paste a question file (JSON) or choose one. You see a preview first; nothing is saved until you confirm,
                and everything is saved as a draft.
            </p>

            <label htmlFor="file" className="mb-1 block text-sm font-medium">
                File
            </label>
            <input id="file" type="file" accept="application/json,.json" onChange={readFile} className="mb-4 block" />

            <label htmlFor="json" className="mb-1 block text-sm font-medium">
                Or paste the JSON
            </label>
            <textarea
                id="json"
                value={json}
                onChange={(e) => setJson(e.target.value)}
                rows={16}
                spellCheck={false}
                className="w-full rounded-lg border border-[#DDE1EC] bg-white p-3 font-mono text-sm"
            />
            {errors?.json && (
                <p role="alert" className="mt-1 text-sm text-[#B8125F]">
                    {errors.json}
                </p>
            )}

            <button
                type="button"
                className={`${button} mt-4`}
                disabled={busy || json.trim() === ''}
                onClick={() =>
                    router.post(
                        '/admin/import/preview',
                        { json },
                        { onStart: () => setBusy(true), onFinish: () => setBusy(false) },
                    )
                }
            >
                {busy ? 'Checking…' : 'Preview'}
            </button>
        </AdminShell>
    );
}
