import { Head, Link } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';
import type { ChangeEvent } from 'react';

import StudentShell from '../components/StudentShell';
import { api } from '../lib/api';
import type { Today, Tower } from '../lib/api';
import { CARDS, openCards, recordProgress } from '../lib/cards';
import {
    MAX_PHOTOS,
    PHOTO_MESSAGES,
    PhotoError,
    addPhoto,
    deleteAllPhotos,
    deletePhoto,
    listPhotos,
} from '../lib/photos';

type Urls = Record<string, string>;

function LockIcon() {
    return (
        <svg
            width="22"
            height="22"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
        >
            <rect x="4" y="11" width="16" height="10" rx="2" />
            <path d="M8 11V7a4 4 0 0 1 8 0v4" />
        </svg>
    );
}

/** A file picker drawn as a button. The real input is visually hidden but keyboard-reachable. */
function PickButton({ label, onPick, busy }: { label: string; onPick: (file: File) => void; busy: boolean }) {
    function change(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        event.target.value = ''; // choosing the same file again must still fire
        if (file) onPick(file);
    }
    return (
        <label
            className={`flex min-h-11 cursor-pointer items-center justify-center rounded-xl border-2 border-brand px-4 font-semibold text-brand focus-within:outline-3 focus-within:outline-offset-2 focus-within:outline-brand ${
                busy ? 'opacity-60' : ''
            }`}
        >
            <span aria-hidden="true">{label}</span>
            <input
                type="file"
                accept="image/*"
                className="sr-only"
                aria-label={label}
                disabled={busy}
                onChange={change}
            />
        </label>
    );
}

export default function Personalize() {
    const [urls, setUrls] = useState<Urls>({});
    const [open, setOpen] = useState<string[]>([]);
    const [error, setError] = useState<string | null>(null);
    const [notice, setNotice] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);
    const [confirmAll, setConfirmAll] = useState(false);
    const created = useRef<string[]>([]);

    const reload = useCallback(async () => {
        const photos = await listPhotos();
        created.current.forEach((url) => URL.revokeObjectURL(url));
        const next: Urls = {};
        for (const photo of photos) next[photo.role] = URL.createObjectURL(photo.blob);
        created.current = Object.values(next);
        setUrls(next);
    }, []);

    useEffect(() => {
        reload().catch(() => setError(PHOTO_MESSAGES.storage));
        // Open the cards the numbers already reach (the numbers come from the student's own API).
        Promise.all([api<Today>('/api/today'), api<Tower>('/api/tower')])
            .then(([today, tower]) => {
                recordProgress({
                    streakDays: today.streak_days,
                    bossCleared: today.boss.state === 'done' && today.boss.cleared === true,
                    lockedIn: tower.locked_in,
                    topicCount: tower.topics.length,
                });
            })
            .catch(() => undefined)
            .finally(() => setOpen(openCards()));
        return () => created.current.forEach((url) => URL.revokeObjectURL(url));
    }, [reload]);

    async function pick(role: string, file: File) {
        setError(null);
        setNotice(null);
        setBusy(true);
        try {
            await addPhoto(role, file);
            await reload();
            setNotice('Photo saved on this phone.');
        } catch (caught) {
            setError(caught instanceof PhotoError ? caught.message : PHOTO_MESSAGES.unusable);
        } finally {
            setBusy(false);
        }
    }

    async function remove(role: string) {
        setError(null);
        setNotice(null);
        try {
            await deletePhoto(role);
            await reload();
            setNotice('Photo removed.');
        } catch {
            setError(PHOTO_MESSAGES.storage);
        }
    }

    async function removeAll() {
        setError(null);
        try {
            await deleteAllPhotos();
            await reload();
            setConfirmAll(false);
            setNotice('All photos were deleted from this phone.');
        } catch {
            setError(PHOTO_MESSAGES.storage);
        }
    }

    const count = Object.keys(urls).length;

    return (
        <StudentShell>
            <Head title="Photos" />
            <h1 className="text-3xl font-bold">Your photos</h1>
            <p className="mt-2 rounded-2xl border border-line bg-white p-4">
                Your photos stay <strong>on this phone only</strong>. They are never uploaded, and nobody else, not even
                the admin, can see them.
            </p>

            <div aria-live="polite">
                {error && (
                    <p role="alert" className="mt-4 rounded-xl border-2 border-pink-ink bg-white p-3 text-pink-ink">
                        <span aria-hidden="true">⚠ </span>
                        {error}
                    </p>
                )}
                {notice && (
                    <p role="status" className="mt-4 rounded-xl border border-brand bg-brand-soft p-3">
                        {notice}
                    </p>
                )}
            </div>

            <section aria-labelledby="bg-title" className="mt-5 rounded-3xl border border-line bg-white p-5">
                <h2 id="bg-title" className="text-xl font-bold">
                    Home background
                </h2>
                <p className="text-muted">Shown behind the Home screen. The text stays on solid cards.</p>
                {urls.background ? (
                    <img
                        src={urls.background}
                        alt=""
                        className="mt-3 aspect-[16/9] w-full rounded-2xl object-cover"
                        data-testid="background-preview"
                    />
                ) : (
                    <p className="mt-3 rounded-2xl bg-brand-soft p-4 text-center">No background photo yet.</p>
                )}
                <div className="mt-3 flex flex-wrap gap-3">
                    <PickButton
                        label={urls.background ? 'Change background photo' : 'Choose background photo'}
                        onPick={(file) => pick('background', file)}
                        busy={busy}
                    />
                    {urls.background && (
                        <button
                            type="button"
                            onClick={() => remove('background')}
                            className="min-h-11 rounded-xl border-2 border-muted px-4 font-semibold"
                        >
                            Remove background
                        </button>
                    )}
                </div>
            </section>

            <section aria-labelledby="cards-title" className="mt-5">
                <h2 id="cards-title" className="text-xl font-bold">
                    Reward cards
                </h2>
                <p className="text-muted">Each card opens when you reach its goal. Put a photo you like on it.</p>
                <ul className="mt-3 grid grid-cols-1 gap-3">
                    {CARDS.map((card) => {
                        const isOpen = open.includes(card.key);
                        const url = urls[card.key];
                        return (
                            <li
                                key={card.key}
                                data-card={card.key}
                                data-open={isOpen ? 'true' : 'false'}
                                className="rounded-3xl border border-line bg-white p-4"
                            >
                                {isOpen ? (
                                    <div className="motion-safe:animate-[card-open_0.5s_ease-out]">
                                        <h3 className="text-lg font-bold">{card.title}</h3>
                                        <p className="text-muted">Open! {card.condition}</p>
                                        {url ? (
                                            <img
                                                src={url}
                                                alt=""
                                                className="mt-3 aspect-[16/9] w-full rounded-2xl object-cover"
                                            />
                                        ) : (
                                            <p className="mt-3 rounded-2xl bg-brand-soft p-4 text-center">
                                                No photo yet.
                                            </p>
                                        )}
                                        <div className="mt-3 flex flex-wrap gap-3">
                                            <PickButton
                                                label={
                                                    url
                                                        ? `Change photo for ${card.title}`
                                                        : `Add photo for ${card.title}`
                                                }
                                                onPick={(file) => pick(card.key, file)}
                                                busy={busy}
                                            />
                                            {url && (
                                                <button
                                                    type="button"
                                                    onClick={() => remove(card.key)}
                                                    className="min-h-11 rounded-xl border-2 border-muted px-4 font-semibold"
                                                >
                                                    Remove photo for {card.title}
                                                </button>
                                            )}
                                        </div>
                                    </div>
                                ) : (
                                    <div className="flex items-start gap-3">
                                        <span className="mt-1 text-muted">
                                            <LockIcon />
                                        </span>
                                        <div>
                                            <h3 className="text-lg font-bold">{card.title}</h3>
                                            <p className="text-muted">
                                                <span className="font-semibold">Locked.</span> {card.condition}
                                            </p>
                                        </div>
                                    </div>
                                )}
                            </li>
                        );
                    })}
                </ul>
            </section>

            <section aria-labelledby="keep-title" className="mt-5 rounded-3xl border border-line bg-white p-5">
                <h2 id="keep-title" className="text-xl font-bold">
                    Keeping your photos
                </h2>
                <ul className="mt-2 list-disc space-y-1 pl-5">
                    <li>
                        {count} of {MAX_PHOTOS} photos saved. Each photo is made smaller and stripped of its location.
                    </li>
                    <li>
                        Adding eigo to your Home Screen helps your photos stay.{' '}
                        <Link href="/settings#install-title" className="font-semibold text-brand underline">
                            How to add it
                        </Link>
                    </li>
                    <li>On a new phone the photos do not come along; you can add them again.</li>
                </ul>

                {confirmAll ? (
                    <div
                        role="alertdialog"
                        aria-label="Delete all photos"
                        className="mt-4 rounded-2xl bg-brand-soft p-4"
                    >
                        <p className="font-semibold">Delete all {count} photos from this phone?</p>
                        <div className="mt-3 flex flex-wrap gap-3">
                            <button
                                type="button"
                                onClick={removeAll}
                                className="min-h-11 rounded-xl bg-brand px-4 font-semibold text-white"
                            >
                                Yes, delete all
                            </button>
                            <button
                                type="button"
                                onClick={() => setConfirmAll(false)}
                                className="min-h-11 rounded-xl border-2 border-muted bg-white px-4 font-semibold"
                            >
                                Cancel
                            </button>
                        </div>
                    </div>
                ) : (
                    <button
                        type="button"
                        disabled={count === 0}
                        onClick={() => setConfirmAll(true)}
                        className="mt-4 min-h-11 rounded-xl border-2 border-muted px-4 font-semibold disabled:opacity-50"
                    >
                        Delete all photos
                    </button>
                )}
            </section>

            <div className="mt-5 flex flex-col gap-2">
                <Link href="/settings" className="flex min-h-11 items-center underline">
                    Change your daily goal in Settings
                </Link>
                <Link href="/" className="flex min-h-11 items-center underline">
                    Back to Home
                </Link>
            </div>
        </StudentShell>
    );
}
