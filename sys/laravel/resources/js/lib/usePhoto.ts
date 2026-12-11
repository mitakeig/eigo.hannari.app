import { useEffect, useState } from 'react';

import { getPhoto } from './photos';

/** The object URL of one stored photo (or null). The URL is released when the screen goes away. */
export function usePhotoUrl(role: string): string | null {
    const [url, setUrl] = useState<string | null>(null);
    useEffect(() => {
        let current: string | null = null;
        let cancelled = false;
        getPhoto(role)
            .then((photo) => {
                if (cancelled || !photo) return;
                current = URL.createObjectURL(photo.blob);
                setUrl(current);
            })
            .catch(() => undefined);
        return () => {
            cancelled = true;
            if (current) URL.revokeObjectURL(current);
        };
    }, [role]);
    return url;
}
