import { Head, Link } from '@inertiajs/react';

import Shell from '../components/Shell';

/** Placeholder until the admin screens (Step 06 and 08). */
export default function Admin({ name }: { name: string }) {
    return (
        <Shell>
            <Head title="Admin" />
            <h1 className="mt-10 text-2xl font-bold">Admin</h1>
            <p className="mt-2 text-[#55607A]">Signed in as {name}.</p>
            <Link href="/" className="mt-6 inline-flex min-h-12 items-center text-[#2B4EFF] underline">
                Back to home
            </Link>
        </Shell>
    );
}
