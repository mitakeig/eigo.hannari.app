import { Head, Link, router } from '@inertiajs/react';

import Shell from '../../components/Shell';

interface Props {
    name: string;
    role: 'student' | 'admin';
}

/** Placeholder until the real Home screen (Step 08). */
export default function Home({ name, role }: Props) {
    return (
        <Shell>
            <Head title="Home" />
            <h1 className="mt-10 text-2xl font-bold">Hello, {name}</h1>
            <p className="mt-2 text-[#55607A]">You are signed in as {role}.</p>

            {role === 'admin' && (
                <Link href="/admin" className="mt-6 inline-flex min-h-12 items-center text-[#2B4EFF] underline">
                    Admin
                </Link>
            )}

            <button
                type="button"
                onClick={() => router.post('/logout')}
                className="mt-8 min-h-12 self-start rounded-lg border border-[#DDE1EC] bg-white px-4 text-base"
            >
                Sign out
            </button>
        </Shell>
    );
}
