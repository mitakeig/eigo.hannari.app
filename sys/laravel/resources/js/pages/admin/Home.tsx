import { Head, Link, router } from '@inertiajs/react';

import Shell from '../../components/Shell';

interface Props {
    name: string;
    role: 'student' | 'admin';
}

/** The admin's landing page: links into the admin area. */
export default function Home({ name, role }: Props) {
    return (
        <Shell>
            <Head title="Home" />
            <h1 className="mt-10 text-2xl font-bold">Hello, {name}</h1>
            <p className="mt-2 text-muted">You are signed in as {role}.</p>

            {/* Only admins reach this page, so the links never depend on the role prop. */}
            <nav aria-label="Admin" className="mt-6 flex flex-col items-start">
                <Link href="/admin" className="inline-flex min-h-12 items-center text-brand underline">
                    Questions
                </Link>
                <Link href="/admin/summary" className="inline-flex min-h-12 items-center text-brand underline">
                    Weekly summary
                </Link>
                <Link href="/admin/import" className="inline-flex min-h-12 items-center text-brand underline">
                    Import questions
                </Link>
            </nav>

            <button
                type="button"
                onClick={() => router.post('/logout')}
                className="mt-8 min-h-12 self-start rounded-lg border border-line bg-white px-4 text-base"
            >
                Sign out
            </button>
        </Shell>
    );
}
