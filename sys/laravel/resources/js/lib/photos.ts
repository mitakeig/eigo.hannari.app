/** The student's photos live ONLY in this browser's IndexedDB (Step 15). Nothing here talks to the
 *  server: no fetch, no form, no Inertia prop. A photo is keyed by its role: the home background or
 *  one reward card, so there is at most one photo per role. */

const DB_NAME = 'eigo-photos';
const STORE = 'photos';
const PERSIST_FLAG = 'eigo-persist-asked';

/** At most this many photos: 1 background + 7 reward cards. */
export const MAX_PHOTOS = 8;
/** The long side is scaled down to this many pixels. */
export const MAX_LONG_SIDE = 1000;
export const JPEG_QUALITY = 0.85;
/** The file the student picks may be at most this big. */
export const MAX_INPUT_BYTES = 10 * 1024 * 1024;
/** All stored photos together stay below this. */
export const MAX_TOTAL_BYTES = 12 * 1024 * 1024;

export interface PhotoRecord {
    role: string;
    blob: Blob;
    width: number;
    height: number;
    addedAt: number;
}

export type PhotoErrorCode = 'too_large' | 'unusable' | 'full' | 'storage';

export class PhotoError extends Error {
    constructor(
        readonly code: PhotoErrorCode,
        message: string,
    ) {
        super(message);
    }
}

export const PHOTO_MESSAGES: Record<PhotoErrorCode, string> = {
    too_large: 'This file is too big (10 MB at most). Please choose a smaller photo.',
    unusable: 'This photo can’t be used. Please choose another photo.',
    full: 'There is no room left for another photo. Remove one first.',
    storage: 'This phone would not save the photo. Please try again.',
};

function openDb(): Promise<IDBDatabase> {
    return new Promise((resolve, reject) => {
        if (!('indexedDB' in window)) {
            reject(new PhotoError('storage', PHOTO_MESSAGES.storage));
            return;
        }
        const request = indexedDB.open(DB_NAME, 1);
        request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: 'role' });
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(new PhotoError('storage', PHOTO_MESSAGES.storage));
    });
}

async function run<T>(mode: IDBTransactionMode, work: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
    const db = await openDb();
    try {
        return await new Promise<T>((resolve, reject) => {
            const transaction = db.transaction(STORE, mode);
            const request = work(transaction.objectStore(STORE));
            transaction.oncomplete = () => resolve(request.result);
            transaction.onerror = () => reject(new PhotoError('storage', PHOTO_MESSAGES.storage));
            transaction.onabort = () => reject(new PhotoError('storage', PHOTO_MESSAGES.storage));
        });
    } finally {
        db.close();
    }
}

export const listPhotos = () => run<PhotoRecord[]>('readonly', (store) => store.getAll());

export async function getPhoto(role: string): Promise<PhotoRecord | undefined> {
    return run<PhotoRecord | undefined>('readonly', (store) => store.get(role));
}

/** Saves (or replaces) the photo for a role, within the count and size limits. */
export async function putPhoto(role: string, blob: Blob, width: number, height: number): Promise<void> {
    const others = (await listPhotos()).filter((photo) => photo.role !== role);
    const total = others.reduce((sum, photo) => sum + photo.blob.size, 0) + blob.size;
    if (others.length + 1 > MAX_PHOTOS || total > MAX_TOTAL_BYTES) {
        throw new PhotoError('full', PHOTO_MESSAGES.full);
    }
    const record: PhotoRecord = { role, blob, width, height, addedAt: Date.now() };
    await run('readwrite', (store) => store.put(record));
}

export const deletePhoto = (role: string) => run('readwrite', (store) => store.delete(role));
export const deleteAllPhotos = () => run('readwrite', (store) => store.clear());

/**
 * Turns a picked file into a small JPEG. Drawing it onto a canvas again drops every piece of
 * metadata (GPS position, camera, time); the orientation is applied first so it still looks upright.
 */
export async function prepareImage(file: File): Promise<{ blob: Blob; width: number; height: number }> {
    if (file.size > MAX_INPUT_BYTES) throw new PhotoError('too_large', PHOTO_MESSAGES.too_large);
    let bitmap: ImageBitmap;
    try {
        bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' });
    } catch {
        throw new PhotoError('unusable', PHOTO_MESSAGES.unusable);
    }
    try {
        const scale = Math.min(1, MAX_LONG_SIDE / Math.max(bitmap.width, bitmap.height));
        const width = Math.max(1, Math.round(bitmap.width * scale));
        const height = Math.max(1, Math.round(bitmap.height * scale));
        const canvas = document.createElement('canvas');
        canvas.width = width;
        canvas.height = height;
        const context = canvas.getContext('2d');
        if (!context) throw new PhotoError('unusable', PHOTO_MESSAGES.unusable);
        context.fillStyle = '#ffffff'; // transparent pictures would turn black in a JPEG
        context.fillRect(0, 0, width, height);
        context.drawImage(bitmap, 0, 0, width, height);
        const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/jpeg', JPEG_QUALITY));
        if (!blob) throw new PhotoError('unusable', PHOTO_MESSAGES.unusable);
        return { blob, width, height };
    } finally {
        bitmap.close();
    }
}

/** Asks the browser once not to clear the stored photos (iOS may clear a site that is not on the Home Screen). */
export async function requestPersistenceOnce(): Promise<void> {
    try {
        if (localStorage.getItem(PERSIST_FLAG)) return;
        localStorage.setItem(PERSIST_FLAG, '1');
        await navigator.storage?.persist?.();
    } catch {
        // Best effort only.
    }
}

/** Adds the picked file for a role: resize, strip metadata, save, then ask for persistence. */
export async function addPhoto(role: string, file: File): Promise<void> {
    const { blob, width, height } = await prepareImage(file);
    await putPhoto(role, blob, width, height);
    await requestPersistenceOnce();
}
