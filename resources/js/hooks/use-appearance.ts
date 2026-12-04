import { useSyncExternalStore } from 'react';

export type Appearance = 'light' | 'dark' | 'system';

const STORAGE_KEY = 'appearance';
const systemDark = () => window.matchMedia('(prefers-color-scheme: dark)');
const listeners = new Set<() => void>();

function current(): Appearance {
    const saved = localStorage.getItem(STORAGE_KEY);
    return saved === 'light' || saved === 'dark' ? saved : 'system';
}

/** The same rule as the script in `resources/views/app.html`, which runs before React loads. */
function apply(appearance: Appearance) {
    const dark = appearance === 'dark' || (appearance === 'system' && systemDark().matches);
    document.documentElement.classList.toggle('dark', dark);
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
}

function setAppearance(appearance: Appearance) {
    if (appearance === 'system') {
        localStorage.removeItem(STORAGE_KEY);
    } else {
        localStorage.setItem(STORAGE_KEY, appearance);
    }
    apply(appearance);
    listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    // Follow the operating system's setting while "system" is chosen.
    const onSystemChange = () => current() === 'system' && apply('system');
    systemDark().addEventListener('change', onSystemChange);

    return () => {
        listeners.delete(listener);
        systemDark().removeEventListener('change', onSystemChange);
    };
}

/** Light, dark or system, saved in this browser. Every toggle on the page stays in step. */
export function useAppearance() {
    const appearance = useSyncExternalStore(subscribe, current, () => 'system' as const);

    return { appearance, setAppearance };
}
