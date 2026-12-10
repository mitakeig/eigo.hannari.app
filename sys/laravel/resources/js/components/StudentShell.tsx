import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

type Tab = 'home' | 'tower' | 'review';

const icon = {
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 2,
    strokeLinecap: 'round',
    strokeLinejoin: 'round',
    'aria-hidden': true,
    width: 26,
    height: 26,
    viewBox: '0 0 24 24',
} as const;

const TABS: { id: Tab; href: string; label: string; svg: ReactNode }[] = [
    {
        id: 'home',
        href: '/',
        label: 'Home',
        svg: <path d="M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" />,
    },
    {
        id: 'tower',
        href: '/tower',
        label: 'Tower',
        svg: (
            <>
                <rect x="5" y="3" width="14" height="5" rx="1" />
                <rect x="4" y="10" width="16" height="5" rx="1" />
                <rect x="3" y="17" width="18" height="4" rx="1" />
            </>
        ),
    },
    {
        id: 'review',
        href: '/review',
        label: 'Review',
        svg: (
            <>
                <path d="M20 12a8 8 0 1 1-2.3-5.6" />
                <path d="M20 4v5h-5" />
            </>
        ),
    },
];

/** Phone-first frame for the student's screens (390 px design width) with the bottom navigation. */
export default function StudentShell({ active, children }: { active?: Tab; children: ReactNode }) {
    const { status } = usePage<{ status?: string | null }>().props;
    return (
        <div className="min-h-screen bg-[#F5F6FA] text-[#12182B]">
            <main className="mx-auto w-full max-w-[430px] px-5 pt-6 pb-28">
                {status && (
                    <p role="status" className="mb-4 rounded-xl border border-[#2B4EFF] bg-[#E6EAFB] px-4 py-3 text-sm">
                        {status}
                    </p>
                )}
                {children}
            </main>
            <nav
                aria-label="Main"
                className="fixed inset-x-0 bottom-0 border-t border-[#DDE1EC] bg-white pb-[env(safe-area-inset-bottom)]"
            >
                <ul className="mx-auto grid max-w-[430px] grid-cols-3">
                    {TABS.map((tab) => (
                        <li key={tab.id}>
                            <Link
                                href={tab.href}
                                aria-current={active === tab.id ? 'page' : undefined}
                                className={`flex min-h-16 flex-col items-center justify-center gap-1 text-sm font-semibold ${
                                    active === tab.id ? 'text-[#2B4EFF]' : 'text-[#55607A]'
                                }`}
                            >
                                <svg {...icon}>{tab.svg}</svg>
                                {tab.label}
                            </Link>
                        </li>
                    ))}
                </ul>
            </nav>
        </div>
    );
}

/** The blank in a question ("____") drawn as an underlined gap. */
export function Stem({ text }: { text: string }) {
    const parts = text.split(/_{4,}/);
    return (
        <>
            {parts.map((part, i) => (
                <span key={i}>
                    {part}
                    {i < parts.length - 1 && (
                        <span
                            role="img"
                            aria-label="blank"
                            className="mx-1 inline-block w-16 translate-y-[-0.15em] border-b-[3px] border-[#12182B]"
                        />
                    )}
                </span>
            ))}
        </>
    );
}
