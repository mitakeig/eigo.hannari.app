import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

/** Frame for the admin screens (desktop friendly, plain, no external assets). */
export default function AdminShell({ title, children }: { title: string; children: ReactNode }) {
    const { status } = usePage<{ status?: string | null }>().props;

    return (
        <div className="min-h-screen bg-[#F5F6FA] text-[#12182B]">
            <header className="border-b border-[#DDE1EC] bg-white">
                <nav className="mx-auto flex max-w-5xl items-center gap-5 px-5 py-3 text-sm" aria-label="Admin">
                    <strong>eigo admin</strong>
                    <Link href="/admin" className="min-h-11 content-center underline-offset-4 hover:underline">
                        Questions
                    </Link>
                    <Link href="/admin/import" className="min-h-11 content-center underline-offset-4 hover:underline">
                        Import
                    </Link>
                    <Link href="/" className="ml-auto min-h-11 content-center underline-offset-4 hover:underline">
                        Home
                    </Link>
                </nav>
            </header>
            <main className="mx-auto max-w-5xl px-5 py-6">
                <h1 className="mb-4 text-2xl font-bold">{title}</h1>
                {status && (
                    <p role="status" className="mb-4 rounded-lg border border-[#2B4EFF] bg-[#E6EAFB] px-4 py-3 text-sm">
                        {status}
                    </p>
                )}
                {children}
            </main>
        </div>
    );
}

export const field = 'min-h-11 w-full rounded-lg border border-[#DDE1EC] bg-white px-3 text-base';
export const button = 'min-h-11 rounded-lg bg-[#2B4EFF] px-4 text-base font-semibold text-white disabled:opacity-50';
export const buttonPlain = 'min-h-11 rounded-lg border border-[#DDE1EC] bg-white px-4 text-base disabled:opacity-50';
