import type { ReactNode } from 'react';

/** Phone-first page frame (390 px design width). No external fonts or scripts. */
export default function Shell({ children }: { children: ReactNode }) {
    return (
        <div className="min-h-screen bg-[#F5F6FA] text-[#12182B]">
            <main className="mx-auto flex min-h-screen w-full max-w-[430px] flex-col px-5 py-8">{children}</main>
        </div>
    );
}
