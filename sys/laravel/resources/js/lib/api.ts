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

export async function api<T>(path: string, body?: unknown): Promise<T> {
    const post = body !== undefined;
    const response = await fetch(path, {
        method: post ? 'POST' : 'GET',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            ...(post ? { 'Content-Type': 'application/json', 'X-CSRF-TOKEN': csrfToken() } : {}),
        },
        body: post ? JSON.stringify(body) : undefined,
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
    mode: 'round' | 'diagnostic';
    total: number;
    answered: number;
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
}

export const startRound = () => api<Round>('/api/rounds', {});
export const startDiagnostic = () => api<Round>('/api/diagnostic', {});
export const sendAnswer = (round_id: number, question_id: number, chosen_index: number, ms_taken?: number) =>
    api<AnswerResult>('/api/attempts', { round_id, question_id, chosen_index, ms_taken });
