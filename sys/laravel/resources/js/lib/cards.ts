/** Reward cards (Step 15). Whether a card is open is worked out on this device from the numbers the
 *  student already sees (tower, streak, boss round) and remembered in this browser only; nothing is
 *  sent to the server. A card, once open, stays open. */

const STORAGE_KEY = 'eigo-cards-v1';

/** What the student has reached. A missing number is "unknown here", not zero. */
export interface Progress {
    lockedIn?: number;
    topicCount?: number;
    streakDays?: number;
    bossCleared?: boolean;
}

export interface CardDef {
    key: string;
    title: string;
    /** Shown on a closed card, in words (never only a blur or a colour). */
    condition: string;
    reached: (p: Progress) => boolean;
}

export const CARDS: CardDef[] = [
    {
        key: 'floor-1',
        title: 'First floor',
        condition: 'Lock in 1 topic (70% or more).',
        reached: (p) => (p.lockedIn ?? 0) >= 1,
    },
    {
        key: 'floor-3',
        title: 'Three floors',
        condition: 'Lock in 3 topics.',
        reached: (p) => (p.lockedIn ?? 0) >= 3,
    },
    {
        key: 'floor-6',
        title: 'Half the tower',
        condition: 'Lock in 6 topics.',
        reached: (p) => (p.lockedIn ?? 0) >= 6,
    },
    {
        key: 'floor-all',
        title: 'The whole tower',
        condition: 'Lock in every topic.',
        reached: (p) => (p.topicCount ?? 0) > 0 && (p.lockedIn ?? 0) >= (p.topicCount ?? 0),
    },
    {
        key: 'streak-7',
        title: '7-day streak',
        condition: 'Study 7 days in a row.',
        reached: (p) => (p.streakDays ?? 0) >= 7,
    },
    {
        key: 'streak-14',
        title: '14-day streak',
        condition: 'Study 14 days in a row.',
        reached: (p) => (p.streakDays ?? 0) >= 14,
    },
    {
        key: 'boss-first',
        title: 'First boss cleared',
        condition: 'Clear a Saturday boss round.',
        reached: (p) => p.bossCleared === true,
    },
];

export const CARD_KEYS = CARDS.map((card) => card.key);

/** Which photo roles exist: the background and one per card. */
export const ROLES = ['background', ...CARD_KEYS];

function read(): Record<string, string> {
    try {
        const parsed: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}');
        return parsed && typeof parsed === 'object' ? (parsed as Record<string, string>) : {};
    } catch {
        return {};
    }
}

/** Keys of the cards that are open on this device. */
export function openCards(): string[] {
    return Object.keys(read()).filter((key) => CARD_KEYS.includes(key));
}

/** Opens every card the numbers now reach. Returns the keys that were closed before. */
export function recordProgress(progress: Progress): string[] {
    const opened = read();
    const fresh: string[] = [];
    for (const card of CARDS) {
        if (!opened[card.key] && card.reached(progress)) {
            opened[card.key] = new Date().toISOString().slice(0, 10);
            fresh.push(card.key);
        }
    }
    if (fresh.length > 0) {
        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(opened));
        } catch {
            // Storage unavailable: the card simply opens again next time.
        }
    }
    return fresh;
}
