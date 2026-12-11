/** Calls the student's JSON API (`/api/*`). The CSRF token is read from the page each time,
 *  because it changes when the user signs in or out. */

export class ApiError extends Error {
    constructor(
        readonly status: number,
        message: string,
        readonly errors: Record<string, string[]> = {},
    ) {
        super(message);
    }
}

function csrfToken(): string {
    return document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content ?? '';
}

export async function api<T>(path: string, body?: unknown, method?: 'PUT' | 'DELETE'): Promise<T> {
    const post = body !== undefined || method !== undefined;
    const response = await fetch(path, {
        method: method ?? (post ? 'POST' : 'GET'),
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            ...(post ? { 'Content-Type': 'application/json', 'X-CSRF-TOKEN': csrfToken() } : {}),
        },
        body: body !== undefined ? JSON.stringify(body) : undefined,
    });
    const data = (await response.json().catch(() => ({}))) as { message?: string; errors?: Record<string, string[]> };
    if (!response.ok) {
        throw new ApiError(response.status, data.message ?? response.statusText, data.errors);
    }
    return data as T;
}

export interface Question {
    id: number;
    position: number;
    topic: string;
    stem: string;
    options: string[];
    answered: boolean;
}

export interface Round {
    round_id: number;
    mode: 'round' | 'diagnostic' | 'boss';
    total: number;
    answered: number;
    correct: number;
    questions: Question[];
}

export interface AnswerResult {
    is_correct: boolean;
    chosen_index: number;
    correct_index: number;
    explanation: string;
    source_url: string | null;
    repeated: boolean;
    answered: number;
    total: number;
    round_complete: boolean;
    /** Only for a finished boss round. */
    cleared: boolean | null;
}

export type RoundKind =
    | { kind?: 'normal' }
    | { kind: 'drill'; topic_id: number }
    | { kind: 'review' }
    | { kind: 'boss' };

export const startRound = (kind: RoundKind = {}) => api<Round>('/api/rounds', kind);
export const startDiagnostic = () => api<Round>('/api/diagnostic', {});
export const sendAnswer = (round_id: number, question_id: number, chosen_index: number, ms_taken?: number) =>
    api<AnswerResult>('/api/attempts', { round_id, question_id, chosen_index, ms_taken });

export interface TopicLine {
    topic_id: number;
    name: string;
    percent: number | null;
}

export interface Boss {
    state: 'locked' | 'ready' | 'in_progress' | 'done' | 'not_enough';
    total: number | null;
    answered: number | null;
    correct: number | null;
    cleared: boolean | null;
}

export interface Today {
    date: string;
    rounds_done: number;
    goal: number;
    streak_days: number;
    done_today: boolean;
    due_reviews: number;
    weak_topics: TopicLine[];
    building_now: TopicLine | null;
    boss: Boss;
    open_round: { round_id: number; answered: number; total: number } | null;
    has_questions: boolean;
    target_level: string;
    exam_date: string | null;
}

export interface TowerTopic {
    topic_id: number;
    name: string;
    status: 'not_measured' | 'measured' | 'locked_in';
    percent: number | null;
    attempts: number;
}

export interface Tower {
    topics: TowerTopic[];
    building_now: number | null;
    locked_in: number;
    weeks: { first_date: string; last_date: string; attempts: number; percent: number | null }[];
}

export interface ReviewLine {
    question_id: number;
    topic: string;
    stem: string;
    step: number;
    due_date: string;
    is_due: boolean;
}

export interface ReviewOverview {
    due_count: number;
    round_size: number;
    items: ReviewLine[];
}

export const LOCK_PERCENT = 70;
