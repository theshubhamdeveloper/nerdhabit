import { readable } from 'svelte/store';

export const now = readable(new Date(), (set) => {
    const update = () => set(new Date());
    update();
    const timer = setInterval(update, 1000);
    return () => clearInterval(timer);
});
