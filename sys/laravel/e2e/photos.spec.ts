import { Buffer } from 'node:buffer';
import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';

// Step 15: photos stay on the device. Demo accounts exist only in local development
// (`laravel migrate:fresh --seed`). The test pictures are generated here (a plain gradient):
// no real photo or person is used.

async function signIn(page: Page) {
    await page.goto('/login');
    await page.getByLabel('Login name').fill('demo-student');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();
}

/** Forgets every photo and opened card of this browser, so a test starts clean. */
async function wipeDevice(page: Page) {
    await page.goto('/personalize');
    await page.evaluate(
        () =>
            new Promise<void>((resolve) => {
                localStorage.clear();
                const request = indexedDB.deleteDatabase('eigo-photos');
                request.onsuccess = () => resolve();
                request.onerror = () => resolve();
                request.onblocked = () => resolve();
            }),
    );
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Your photos', exact: true })).toBeVisible();
}

/** A JPEG made in the browser from a canvas (width x height). */
async function makeJpeg(page: Page, width: number, height: number): Promise<Buffer> {
    const base64 = await page.evaluate(
        async ([w, h]) => {
            const canvas = document.createElement('canvas');
            canvas.width = w;
            canvas.height = h;
            const context = canvas.getContext('2d')!;
            const gradient = context.createLinearGradient(0, 0, w, h);
            gradient.addColorStop(0, '#2B4EFF');
            gradient.addColorStop(1, '#F5538A');
            context.fillStyle = gradient;
            context.fillRect(0, 0, w, h);
            const blob = await new Promise<Blob>((resolve) => canvas.toBlob((b) => resolve(b!), 'image/jpeg', 0.9));
            const bytes = new Uint8Array(await blob.arrayBuffer());
            let text = '';
            for (const byte of bytes) text += String.fromCharCode(byte);
            return btoa(text);
        },
        [width, height],
    );
    return Buffer.from(base64, 'base64');
}

/** Inserts an EXIF segment with a (made-up) GPS position right after the JPEG start marker. */
function withGps(jpeg: Buffer): Buffer {
    const tiff = Buffer.alloc(80);
    tiff.write('II', 0, 'ascii');
    tiff.writeUInt16LE(42, 2);
    tiff.writeUInt32LE(8, 4); // IFD0 at 8
    tiff.writeUInt16LE(1, 8); // one entry: GPSInfo
    tiff.writeUInt16LE(0x8825, 10);
    tiff.writeUInt16LE(4, 12); // LONG
    tiff.writeUInt32LE(1, 14);
    tiff.writeUInt32LE(26, 18); // GPS IFD at 26
    tiff.writeUInt32LE(0, 22);
    tiff.writeUInt16LE(2, 26); // GPS IFD: two entries
    tiff.writeUInt16LE(1, 28); // GPSLatitudeRef = "N"
    tiff.writeUInt16LE(2, 30);
    tiff.writeUInt32LE(2, 32);
    tiff.write('N\0', 36, 'ascii');
    tiff.writeUInt16LE(2, 40); // GPSLatitude = 35/1, 40/1, 0/1
    tiff.writeUInt16LE(5, 42);
    tiff.writeUInt32LE(3, 44);
    tiff.writeUInt32LE(56, 48);
    tiff.writeUInt32LE(0, 52);
    [35, 1, 40, 1, 0, 1].forEach((n, i) => tiff.writeUInt32LE(n, 56 + i * 4));
    const body = Buffer.concat([Buffer.from('Exif\0\0', 'binary'), tiff]);
    const header = Buffer.from([0xff, 0xe1, (body.length + 2) >> 8, (body.length + 2) & 0xff]);
    return Buffer.concat([jpeg.subarray(0, 2), header, body, jpeg.subarray(2)]);
}

interface Stored {
    type: string;
    width: number;
    height: number;
    markers: number[];
    hasExifText: boolean;
}

/** Reads a stored photo from IndexedDB and lists its JPEG segment markers. */
async function stored(page: Page, role: string): Promise<Stored | null> {
    return page.evaluate(async (key) => {
        const db = await new Promise<IDBDatabase>((resolve, reject) => {
            const request = indexedDB.open('eigo-photos');
            request.onsuccess = () => resolve(request.result);
            request.onerror = () => reject(request.error);
        });
        const record = await new Promise<{ blob: Blob; width: number; height: number } | undefined>((resolve) => {
            const request = db.transaction('photos').objectStore('photos').get(key);
            request.onsuccess = () => resolve(request.result);
        });
        db.close();
        if (!record) return null;
        const bytes = new Uint8Array(await record.blob.arrayBuffer());
        const markers: number[] = [];
        let position = 2;
        while (position + 4 < bytes.length && bytes[position] === 0xff) {
            const marker = bytes[position + 1];
            if (marker === 0xda) break; // start of the picture data
            markers.push(marker);
            position += 2 + ((bytes[position + 2] << 8) | bytes[position + 3]);
        }
        const head = new TextDecoder('latin1').decode(bytes.subarray(0, 2000));
        return {
            type: record.blob.type,
            width: record.width,
            height: record.height,
            markers,
            hasExifText: head.includes('Exif') || head.includes('GPS'),
        };
    }, role);
}

async function photoCount(page: Page): Promise<number> {
    return page.evaluate(
        () =>
            new Promise<number>((resolve) => {
                const request = indexedDB.open('eigo-photos');
                request.onupgradeneeded = () => request.result.createObjectStore('photos', { keyPath: 'role' });
                request.onsuccess = () => {
                    const db = request.result;
                    const count = db.transaction('photos').objectStore('photos').count();
                    count.onsuccess = () => {
                        db.close();
                        resolve(count.result);
                    };
                };
            }),
    );
}

test('a photo is saved on the device only: resized, no location, shown on Home, deleted completely', async ({
    page,
}) => {
    const requests: { method: string; url: string; type: string; size: number }[] = [];
    page.on('request', (request) =>
        requests.push({
            method: request.method(),
            url: request.url(),
            type: request.headers()['content-type'] ?? '',
            size: request.postDataBuffer()?.length ?? 0,
        }),
    );

    await signIn(page);
    await wipeDevice(page);

    // A 2400 x 1200 picture that carries a GPS position.
    const original = withGps(await makeJpeg(page, 2400, 1200));
    expect(original.includes(Buffer.from('Exif'))).toBe(true);

    await page.getByLabel('Choose background photo').setInputFiles({
        name: 'gradient.jpg',
        mimeType: 'image/jpeg',
        buffer: original,
    });
    await expect(page.getByRole('status').filter({ hasText: 'Photo saved on this phone.' })).toBeVisible();
    await expect(page.getByTestId('background-preview')).toBeVisible();

    // What was stored: a JPEG, long side 1000 px, with no EXIF/GPS segment at all (APP1 = 0xE1).
    const saved = await stored(page, 'background');
    expect(saved).not.toBeNull();
    expect(saved!.type).toBe('image/jpeg');
    expect(Math.max(saved!.width, saved!.height)).toBe(1000);
    expect(saved!.markers).not.toContain(0xe1);
    expect(saved!.hasExifText).toBe(false);

    // Home shows it behind solid cards, and it is still there after a reload.
    await page.goto('/');
    await expect(page.getByTestId('home-background')).toHaveAttribute('style', /blob:/);
    await expect(page.getByRole('heading', { name: 'Today’s build' })).toBeVisible();
    await page.reload();
    await expect(page.getByTestId('home-background')).toHaveAttribute('style', /blob:/);

    // Delete everything: the database is empty and Home has no background.
    await page.goto('/personalize');
    await page.getByRole('button', { name: 'Delete all photos' }).click();
    await page.getByRole('button', { name: 'Yes, delete all' }).click();
    await expect(page.getByRole('status').filter({ hasText: 'All photos were deleted' })).toBeVisible();
    expect(await photoCount(page)).toBe(0);
    await page.goto('/');
    await expect(page.getByTestId('home-background')).toHaveCount(0);

    // Privacy: no picture left the browser. Nothing but GET pages and the usual API calls was sent.
    const big = requests.filter((r) => r.method !== 'GET' && r.size > 2000);
    expect(big, JSON.stringify(big)).toEqual([]);
    expect(requests.filter((r) => /image\/|multipart/i.test(r.type))).toEqual([]);
    // The app's own server never saw a photo address (the dev build's script files on :5173 are not the app server).
    expect(requests.filter((r) => new URL(r.url).port === '8000' && /photo/i.test(new URL(r.url).pathname))).toEqual(
        [],
    );
    expect(requests.filter((r) => r.method !== 'GET' && /photo/i.test(new URL(r.url).pathname))).toEqual([]);
    expect(requests.filter((r) => r.method !== 'GET' && /personalize/.test(r.url))).toEqual([]);
});

test('files that cannot be used are refused with a clear message', async ({ page }) => {
    await signIn(page);
    await wipeDevice(page);

    await page.getByLabel('Choose background photo').setInputFiles({
        name: 'huge.jpg',
        mimeType: 'image/jpeg',
        buffer: Buffer.alloc(11 * 1024 * 1024, 1),
    });
    await expect(page.getByRole('alert')).toContainText('too big');

    await page.getByLabel('Choose background photo').setInputFiles({
        name: 'not-a-picture.jpg',
        mimeType: 'image/jpeg',
        buffer: Buffer.from('this is plain text, not a picture'),
    });
    await expect(page.getByRole('alert')).toContainText('can’t be used');
    expect(await photoCount(page)).toBe(0);
});

test('reward cards: closed ones say how to open them; an open one takes a photo and can be cleared', async ({
    page,
}) => {
    await signIn(page);
    await wipeDevice(page);

    // Every closed card shows a lock and the goal in words.
    const closed = page.locator('li[data-card][data-open="false"]');
    for (const card of await closed.all()) {
        await expect(card).toContainText('Locked.');
    }

    // Open one card the way the app does (this device's own record), then add a photo to it.
    await page.evaluate(() => localStorage.setItem('eigo-cards-v1', JSON.stringify({ 'floor-1': '2026-12-12' })));
    await page.reload();
    const card = page.locator('li[data-card="floor-1"]');
    await expect(card).toHaveAttribute('data-open', 'true');
    await card.getByLabel('Add photo for First floor').setInputFiles({
        name: 'card.jpg',
        mimeType: 'image/jpeg',
        buffer: await makeJpeg(page, 800, 600),
    });
    await expect(card.locator('img')).toBeVisible();
    expect(await stored(page, 'floor-1')).not.toBeNull();

    await card.getByRole('button', { name: 'Remove photo for First floor' }).click();
    await expect(card.locator('img')).toHaveCount(0);
    expect(await photoCount(page)).toBe(0);
});
